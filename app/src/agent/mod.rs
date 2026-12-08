//! AI agent mode (docs/AI-MODE.md): a local pipe lets an authenticated agent
//! drive tabs of the "Agentes" workspace only.

pub mod cli;
mod exec;
pub mod log;
pub mod pipe;
pub mod proto;
pub mod rules;
pub mod script;
pub mod token;
pub mod winsec;

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};
use winit::event_loop::EventLoopProxy;

pub use exec::{execute, AgentJob, Op};
use log::Entry;
use proto::{Cmd, Response, WaitTarget};

use crate::UserEvent;

/// Commands per second the pipe accepts.
const RATE_PER_SECOND: u32 = 20;
/// Longest a single step may take on the event loop.
const STEP_TIMEOUT: Duration = Duration::from_secs(30);

/// Authenticates requests on the pipe threads and forwards them to the event loop.
pub struct Gateway {
    proxy: EventLoopProxy<UserEvent>,
    token: Mutex<String>,
    limiter: Mutex<proto::RateLimiter>,
    revoked: AtomicBool,
    server: Mutex<Option<pipe::Server>>,
    nonce: AtomicU64,
}

/// Starts agent mode: token file, then the pipe. `None` when either fails
/// (for example another Godri already owns the pipe); the browser runs on without it.
pub fn start(proxy: EventLoopProxy<UserEvent>) -> Option<Arc<Gateway>> {
    let token = token::load_or_create().ok()?;
    let gateway = Arc::new(Gateway {
        proxy,
        token: Mutex::new(token),
        limiter: Mutex::new(proto::RateLimiter::new(RATE_PER_SECOND, Instant::now())),
        revoked: AtomicBool::new(false),
        server: Mutex::new(None),
        nonce: AtomicU64::new(unix_now() as u64),
    });
    let handler = gateway.clone();
    let server = pipe::start(Arc::new(move |line| handler.handle_line(line))).ok()?;
    *gateway.server.lock().ok()? = Some(server);
    Some(gateway)
}

/// Downloads from agent tabs need the human's yes.
pub fn confirm_download(url: &str, file_name: &str) -> bool {
    let name: String = file_name.chars().filter(|c| !c.is_control()).take(120).collect();
    let text = format!("A IA quer baixar \"{name}\" de {}.

Permitir o download?", log::host_of(url));
    winsec::confirm("Godri: download pedido pela IA", &text)
}

fn unix_now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

impl Gateway {
    /// One request line in, one response line out.
    pub fn handle_line(&self, line: &str) -> String {
        self.answer(line).to_line()
    }

    fn answer(&self, line: &str) -> Response {
        if !self.limiter.lock().is_ok_and(|mut l| l.allow(Instant::now())) {
            return Response::err("rate_limited");
        }
        let Ok(envelope) = proto::parse_envelope(line) else { return Response::err("bad_request") };
        if self.revoked.load(Ordering::SeqCst) {
            return Response::err("revoked");
        }
        if !self.token_matches(&envelope.token) {
            log::append(&Entry { unix: unix_now(), cmd: "denied", tab: None, host: "-" });
            return Response::err("unauthorized");
        }
        match envelope.into_cmd() {
            Ok(cmd) => self.dispatch(cmd),
            Err(code) => Response::err(code),
        }
    }

    fn token_matches(&self, offered: &str) -> bool {
        self.token.lock().is_ok_and(|t| token::accepts(&t, offered))
    }

    fn dispatch(&self, cmd: Cmd) -> Response {
        let id = cmd.tab_id();
        if let Some(id) = id.filter(|_| cmd.touches_page()) {
            if let Some(stop) = self.hand_off_if_needed(id) {
                return stop;
            }
        }
        if let Cmd::Status { id: Some(id) } = &cmd {
            let _ = self.hand_off_if_needed(*id);
        }
        match cmd {
            Cmd::Type { id, selector, text } => self.type_text(id, selector, text),
            Cmd::Wait { id, target, timeout_ms } => {
                let budget = proto::wait_budget(timeout_ms);
                self.wait(id, &target, budget)
            }
            other => self.step(Op::Cmd(other)),
        }
    }

    /// Looks at the page before a command runs. When a login, card field,
    /// captcha or payment page is there, the tab goes to the human and the
    /// command is answered with `waiting_human` instead of running.
    fn hand_off_if_needed(&self, id: u32) -> Option<Response> {
        let seen = self.step(Op::Detect { id });
        if !seen.ok {
            return Some(seen);
        }
        let reason = seen.data.as_ref()?.get("detected")?.as_str()?.to_string();
        let handed = self.step(Op::Cmd(Cmd::Handoff { id, reason: Some(reason.clone()) }));
        let refusal = Response::err_with("waiting_human", json!({ "reason": reason }));
        Some(if handed.ok { refusal } else { handed })
    }

    /// Stops the agent for good: the token is replaced, the pipe closes, and
    /// every request is refused until the browser restarts.
    pub fn revoke(&self) {
        self.revoked.store(true, Ordering::SeqCst);
        if let Ok(mut token) = self.token.lock() {
            *token = token::rotate().unwrap_or_default();
        }
        if let Some(server) = self.server.lock().ok().and_then(|mut s| s.take()) {
            server.stop();
        }
    }

    /// True until "Parar IA" is pressed.
    pub fn active(&self) -> bool {
        !self.revoked.load(Ordering::SeqCst)
    }

    /// Sends one step to the event loop and waits for its answer.
    fn step(&self, op: Op) -> Response {
        let (reply, answer) = mpsc::channel();
        if self.proxy.send_event(UserEvent::Agent(AgentJob { op, reply })).is_err() {
            return Response::err("browser_closed");
        }
        answer.recv_timeout(STEP_TIMEOUT).unwrap_or_else(|_| Response::err("timeout"))
    }

    /// `type` in two steps: look at the element, apply the rules, then write.
    fn type_text(&self, id: u32, selector: String, text: String) -> Response {
        let nonce = self.nonce.fetch_add(1, Ordering::SeqCst);
        let found = self.step(Op::TypeFind { id, selector, nonce });
        if !found.ok {
            return found;
        }
        let facts: rules::ElementFacts = found.data.and_then(|d| serde_json::from_value(d).ok()).unwrap_or_default();
        if let Some(refusal) = rules::refuse_type(&facts) {
            self.step(Op::TypeAbort { id, nonce });
            return Response::err(refusal);
        }
        self.step(Op::TypeApply { id, nonce, text })
    }

    /// `wait`: polls from this thread so the event loop stays free.
    fn wait(&self, id: u32, target: &str, budget_ms: u64) -> Response {
        let deadline = Instant::now() + Duration::from_millis(budget_ms);
        let wanted = WaitTarget::parse(target);
        let mut answer = self.step(Op::Cmd(Cmd::Wait { id, target: target.to_string(), timeout_ms: None }));
        loop {
            if !answer.ok || is_ready(answer.data.as_ref()) {
                return answer;
            }
            if Instant::now() >= deadline {
                return Response::err("timeout");
            }
            std::thread::sleep(proto::POLL_INTERVAL);
            answer = self.step(Op::Probe { id, target: wanted.clone() });
        }
    }
}

fn is_ready(data: Option<&Value>) -> bool {
    data.and_then(|d| d.get("ready")).and_then(Value::as_bool) == Some(true)
}
