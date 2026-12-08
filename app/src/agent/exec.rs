//! Runs agent operations on the event-loop thread, where the tabs live.
//! Page scripts answer through callbacks that send straight to the waiting
//! connection, so the loop never blocks on a page.

use std::fmt;
use std::sync::mpsc::Sender;

use serde_json::{json, Value};

use super::log::{self, Entry};
use super::rules;
use super::proto::{clean_reason, Cmd, Response, WaitTarget};
use super::script;
use crate::settings::Settings;
use crate::tabs::{AgentInfo, Tabs};

/// One step of work for the event loop. `Cmd` is a wire command; the rest are
/// the steps the gateway chains for `type` and `wait`.
pub enum Op {
    Cmd(Cmd),
    TypeFind { id: u32, selector: String, nonce: u64 },
    TypeApply { id: u32, nonce: u64, text: String },
    TypeAbort { id: u32, nonce: u64 },
    Probe { id: u32, target: WaitTarget },
    /// Is the page one a human must handle (login, card, captcha, payment)?
    Detect { id: u32 },
}

pub struct AgentJob {
    pub op: Op,
    pub reply: Sender<Response>,
}

impl fmt::Debug for AgentJob {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentJob")
    }
}

/// Executes one job. True when the tab list changed and the UI needs a snapshot.
pub fn execute(tabs: &mut Tabs, settings: &Settings, job: AgentJob, now: i64) -> bool {
    let AgentJob { op, reply } = job;
    match op {
        Op::Cmd(cmd) => run_cmd(tabs, settings, cmd, &reply, now),
        Op::TypeFind { id, selector, nonce } => {
            note(tabs, now, "type", Some(id));
            eval_on(tabs, id, script::type_find(&selector, nonce), &reply, script::shape_facts);
            false
        }
        Op::TypeApply { id, nonce, text } => {
            eval_on(tabs, id, script::type_apply(nonce, &text), &reply, script::shape_action);
            false
        }
        Op::TypeAbort { id, nonce } => {
            eval_on(tabs, id, script::type_abort(nonce), &reply, script::shape_action);
            false
        }
        Op::Detect { id } => {
            detect(tabs, id, &reply);
            false
        }
        Op::Probe { id, target } => {
            probe(tabs, id, &target, &reply);
            false
        }
    }
}

fn run_cmd(tabs: &mut Tabs, settings: &Settings, cmd: Cmd, reply: &Sender<Response>, now: i64) -> bool {
    if let Cmd::Open { url } = &cmd {
        let id = tabs.agent_open(url);
        log::append(&Entry { unix: now, cmd: "open", tab: Some(id), host: &log::host_of(url) });
        send(reply, Response::ok(json!({ "id": id })));
        return true;
    }
    note(tabs, now, cmd.name(), cmd.tab_id());
    if let Some(id) = cmd.tab_id() {
        if let Err(refusal) = check_tab(tabs, id, &cmd) {
            send(reply, refusal);
            return false;
        }
    }
    match cmd {
        Cmd::Tabs {} => send(reply, Response::ok(json!({ "tabs": tabs.agent_infos().iter().map(view).collect::<Vec<_>>() }))),
        Cmd::Goto { id, url } => {
            tabs.agent_load(id, &url);
            send(reply, Response::ok(json!({ "id": id })));
        }
        Cmd::Read { id } => eval_on(tabs, id, script::read(), reply, script::shape_read),
        Cmd::Click { id, selector } => eval_on(tabs, id, script::click(&selector), reply, script::shape_action),
        Cmd::Eval { id, js } => eval_on(tabs, id, script::eval(&js), reply, script::shape_action),
        Cmd::Wait { id, target, .. } => probe(tabs, id, &WaitTarget::parse(&target), reply),
        Cmd::Screenshot { .. } => send(reply, Response::err("unsupported: this build has no page capture")),
        Cmd::Close { id } => {
            tabs.agent_close(id, settings);
            send(reply, Response::ok(json!({ "closed": id })));
            return true;
        }
        Cmd::Handoff { id, reason } => return handoff(tabs, settings, id, reason, reply),
        Cmd::Status { id: Some(id) } => status(tabs, id, reply),
        Cmd::Status { id: None } => {
            send(reply, Response::ok(json!({ "agentTabs": tabs.agent_infos().len() })));
        }
        Cmd::Open { .. } | Cmd::Type { .. } => send(reply, Response::err("internal")),
    }
    false
}

/// Scope check for every tab-bound command: user tabs look like missing ones,
/// and tabs the human holds refuse everything that acts on the page.
fn check_tab(tabs: &Tabs, id: u32, cmd: &Cmd) -> Result<AgentInfo, Response> {
    let info = tabs.agent_info(id).ok_or_else(|| Response::err("no_such_tab"))?;
    let blocked = matches!(cmd, Cmd::Goto { .. }) || cmd.touches_page();
    match (&info.waiting, blocked) {
        (Some(reason), true) => Err(Response::err_with("waiting_human", json!({ "reason": reason }))),
        _ => Ok(info),
    }
}

fn handoff(tabs: &mut Tabs, settings: &Settings, id: u32, reason: Option<String>, reply: &Sender<Response>) -> bool {
    let reason = clean_reason(reason.as_deref().unwrap_or(""));
    let reason = if reason.is_empty() { "A IA pediu ajuda".to_string() } else { reason };
    let done = tabs.agent_set_waiting(id, reason, settings);
    let answer = if done { Response::ok(json!({ "state": "waiting_human" })) } else { Response::err("no_such_tab") };
    send(reply, answer);
    done
}

fn status(tabs: &Tabs, id: u32, reply: &Sender<Response>) {
    match tabs.agent_info(id) {
        Some(info) => send(reply, Response::ok(view(&info))),
        None => send(reply, Response::err("no_such_tab")),
    }
}

fn view(info: &AgentInfo) -> Value {
    let state = if info.waiting.is_some() { "waiting_human" } else { "ready" };
    json!({
        "id": info.id,
        "url": info.url,
        "title": info.title,
        "loading": info.loading,
        "state": state,
        "reason": info.waiting,
    })
}

/// Answers `{detected: reason | null}`; a tab the human already holds refuses.
fn detect(tabs: &Tabs, id: u32, reply: &Sender<Response>) {
    let Some(info) = tabs.agent_info(id) else {
        send(reply, Response::err("no_such_tab"));
        return;
    };
    if let Some(reason) = info.waiting {
        send(reply, Response::err_with("waiting_human", json!({ "reason": reason })));
    } else if tabs.agent_resumed_here(id) {
        send(reply, Response::ok(json!({ "detected": null })));
    } else if rules::is_payment_page(&info.url) {
        send(reply, Response::ok(json!({ "detected": rules::PAYMENT_REASON })));
    } else {
        eval_on(tabs, id, script::detect(), reply, script::shape_detect);
    }
}

fn probe(tabs: &Tabs, id: u32, target: &WaitTarget, reply: &Sender<Response>) {
    if *target == WaitTarget::Load && tabs.agent_info(id).is_some_and(|i| i.loading) {
        send(reply, Response::ok(json!({ "ready": false })));
        return;
    }
    eval_on(tabs, id, script::probe(target), reply, script::shape_probe);
}

/// Runs `js` in the agent tab; `shape` turns the page's answer into the reply.
fn eval_on(tabs: &Tabs, id: u32, js: String, reply: &Sender<Response>, shape: fn(&str) -> Response) {
    let Some(engine) = tabs.agent_engine(id) else {
        send(reply, Response::err("no_such_tab"));
        return;
    };
    let answer = reply.clone();
    let started = engine.eval(&js, Box::new(move |raw| send(&answer, shape(&raw))));
    if !started {
        send(reply, Response::err("eval_failed"));
    }
}

fn send(reply: &Sender<Response>, response: Response) {
    let _ = reply.send(response);
}

/// Log line for a command on an existing tab; the host comes from the tab.
fn note(tabs: &Tabs, now: i64, cmd: &str, id: Option<u32>) {
    let host = id.and_then(|i| tabs.agent_info(i)).map_or_else(|| "-".to_string(), |i| log::host_of(&i.url));
    log::append(&Entry { unix: now, cmd, tab: id, host: &host });
}
