//! One research task from start to finish: check the pinned files, start the helper (hidden,
//! loopback only, in a temporary profile), connect, run the read-only agent, and stop the helper.
//! Everything the helper owns is released when this returns, or when Godri dies (the job object).

use std::time::Duration;

use serde_json::json;

use crate::ai_chat::{AiError, ChatRequest};

use super::mcp::{HttpMcp, McpError, Tool};
use super::pin::{self, Pin, PinError};
use super::process::{self, Profile};
use super::rate::MIN_GAP;
use super::research::{self, Deps, Outcome, PageError, Pages};
use super::audit;

/// How long the helper may take to answer after it starts.
const START_WAIT: Duration = Duration::from_secs(20);

#[derive(Debug, PartialEq, Eq)]
pub enum StartError {
    /// The binary is missing, unpinned or does not match its pinned hash.
    Pin(PinError),
    /// A folder, port or process could not be set up.
    System,
    /// The helper did not come up.
    Helper(McpError),
}

/// The real page loader: navigate, then read the page as markdown.
struct McpPages(HttpMcp);

impl Pages for McpPages {
    fn load(&mut self, url: &str) -> Result<String, PageError> {
        self.0.call(Tool::Navigate, json!({ "url": url })).map_err(|_| PageError)?;
        self.0.call(Tool::Markdown, json!({})).map_err(|_| PageError)
    }
}

/// Runs the agent on a connected helper. Sites are audited (host only) and spaced.
pub fn drive(mcp: HttpMcp, task: &str, ask: &mut dyn FnMut(&ChatRequest) -> Result<String, AiError>) -> Outcome {
    drive_with(mcp, task, ask, &mut audit::record, &mut std::thread::sleep)
}

/// `drive` with the audit log and the clock passed in, so tests touch neither the disk nor time.
fn drive_with(
    mcp: HttpMcp,
    task: &str,
    ask: &mut dyn FnMut(&ChatRequest) -> Result<String, AiError>,
    record: &mut dyn FnMut(&str),
    sleep: &mut dyn FnMut(Duration),
) -> Outcome {
    let mut pages = McpPages(mcp);
    research::run(task, &mut Deps { ask, pages: &mut pages, audit: record, sleep, gap: MIN_GAP })
}

/// Runs `task` with a fresh helper. `configured` is the user's `obscuraPath` setting and
/// `stealth` the effective state of the global switch.
pub fn run_task(configured: Option<&str>, stealth: bool, task: &str, ask: &mut dyn FnMut(&ChatRequest) -> Result<String, AiError>) -> Result<Outcome, StartError> {
    let pin = Pin::embedded().map_err(StartError::Pin)?;
    let exe = pin::resolve_binary(configured, pin::default_dir().as_deref()).map_err(StartError::Pin)?;
    // Held until the end: the verified files cannot be swapped while the helper runs.
    let verified = pin::verify(&pin, &exe).map_err(StartError::Pin)?;

    let base = std::env::temp_dir();
    process::sweep_stale(&base);
    let profile = Profile::create_in(&base).map_err(|_| StartError::System)?;
    let port = process::free_loopback_port().map_err(|_| StartError::System)?;
    let token = process::fresh_token().map_err(|_| StartError::System)?;
    let launch = process::obscura_launch(verified.exe(), port, stealth, &token, profile.path());
    let mut running = process::spawn(&launch, profile).map_err(|_| StartError::System)?;
    let mcp = HttpMcp::connect(port, &token, START_WAIT, || running.is_alive()).map_err(StartError::Helper)?;
    let outcome = drive(mcp, task, ask);
    drop(running); // kills the helper and deletes the profile before the files are released
    Ok(outcome)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai_chat::Role;
    use crate::obscura::fake::FakeObscura;

    const TOKEN: &str = "t0ken";

    #[test]
    fn a_full_task_over_the_mcp_wire_calls_only_navigate_and_markdown() {
        let results = "[Rust](//duckduckgo.com/l/?uddg=https%3A%2F%2Fblog.rust-lang.org%2Fpost)";
        let fake = FakeObscura::start(
            TOKEN,
            &[("https://duckduckgo.com/html/?q=rust", results), ("https://blog.rust-lang.org/post", "Rust 2.0 is out.")],
        );
        let mcp = HttpMcp::connect(fake.port(), TOKEN, Duration::from_secs(5), || true).unwrap();
        let mut script = [
            r#"{"tool":"search","query":"rust"}"#,
            r##"{"tool":"click","selector":"#buy"}"##,
            r#"{"tool":"fetch","url":"https://blog.rust-lang.org/post"}"#,
            r#"{"tool":"final","answer":"Rust 2.0 is out."}"#,
        ]
        .into_iter();
        let mut seen_system = false;
        let mut ask = |req: &ChatRequest| {
            seen_system |= req.messages.first().is_some_and(|m| m.role == Role::System);
            script.next().map(str::to_string).ok_or(AiError::NoProvider)
        };
        let mut audited = Vec::new();
        let outcome = drive_with(mcp, "rust news", &mut ask, &mut |h: &str| audited.push(h.to_string()), &mut |_| {});
        assert_eq!(audited, ["duckduckgo.com", "blog.rust-lang.org"]);
        assert_eq!(outcome, Outcome::Answer("Rust 2.0 is out.".into()));
        assert!(seen_system);
        assert_eq!(fake.urls_visited(), ["https://duckduckgo.com/html/?q=rust", "https://blog.rust-lang.org/post"]);
        let tools = fake.tools_called();
        assert!(!tools.is_empty());
        assert!(tools.iter().all(|t| t == "browser_navigate" || t == "browser_markdown"), "{tools:?}");
    }

    #[test]
    fn nothing_starts_while_the_binary_is_unpinned_or_missing() {
        let mut ask = |_: &ChatRequest| -> Result<String, AiError> { panic!("the model must not be asked") };
        let outcome = run_task(Some(r"C:\definitely\not\here\obscura.exe"), false, "t", &mut ask);
        assert!(matches!(outcome, Err(StartError::Pin(_))), "{outcome:?}");
        let outcome = run_task(Some(r"C:\Windows\System32\cmd.exe"), false, "t", &mut ask);
        assert_eq!(outcome, Err(StartError::Pin(PinError::NoBinary)));
    }
}
