//! The named-pipe server: `\\.\pipe\godri-agent`, current user only, local
//! clients only, JSON lines. It knows nothing about commands; every request
//! line goes to the handler and its answer goes back as one line.

use std::fs::File;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;

use super::winsec;

pub const PIPE_NAME: &str = r"\\.\pipe\godri-agent";
/// Longest request line accepted.
pub const MAX_REQUEST: usize = 128 * 1024;
const MAX_CONNECTIONS: usize = 16;

pub type Handler = Arc<dyn Fn(&str) -> String + Send + Sync>;

pub struct Server {
    stop: Arc<AtomicBool>,
}

impl Server {
    /// Stops accepting connections; the pipe name disappears when the last
    /// open connection ends.
    pub fn stop(&self) {
        self.stop.store(true, Ordering::SeqCst);
        // The accept loop is blocked in ConnectNamedPipe; a throwaway client wakes it.
        let _ = std::fs::OpenOptions::new().read(true).write(true).open(PIPE_NAME);
    }
}

/// Claims the pipe name and starts accepting connections on a background thread.
pub fn start(handler: Handler) -> io::Result<Server> {
    let first = winsec::create_pipe_instance(PIPE_NAME, true)?;
    let stop = Arc::new(AtomicBool::new(false));
    let flag = stop.clone();
    std::thread::Builder::new()
        .name("agent-pipe".into())
        .spawn(move || accept_loop(first, &flag, &handler))?;
    Ok(Server { stop })
}

fn accept_loop(mut pipe: File, stop: &AtomicBool, handler: &Handler) {
    let active = Arc::new(AtomicUsize::new(0));
    loop {
        if winsec::wait_for_client(&pipe).is_err() || stop.load(Ordering::SeqCst) {
            return;
        }
        let Ok(next) = winsec::create_pipe_instance(PIPE_NAME, false) else { return };
        let connection = std::mem::replace(&mut pipe, next);
        if active.fetch_add(1, Ordering::SeqCst) >= MAX_CONNECTIONS {
            active.fetch_sub(1, Ordering::SeqCst);
            continue;
        }
        let (handler, active) = (handler.clone(), active.clone());
        let spawned = std::thread::Builder::new().name("agent-conn".into()).spawn(move || {
            serve(connection, &handler);
            active.fetch_sub(1, Ordering::SeqCst);
        });
        if spawned.is_err() {
            return;
        }
    }
}

fn serve(connection: File, handler: &Handler) {
    let mut reader = BufReader::new(&connection);
    let mut writer = &connection;
    loop {
        let reply = match read_line_capped(&mut reader, MAX_REQUEST) {
            Ok(Line::Text(line)) => handler(&line),
            Ok(Line::TooLong) => r#"{"ok":false,"error":"request_too_large"}"#.to_string(),
            Ok(Line::End) | Err(_) => break,
        };
        if writer.write_all(reply.as_bytes()).and_then(|()| writer.write_all(b"\n")).is_err() {
            break;
        }
    }
    let _ = writer.flush();
    let _ = connection.sync_all(); // lets the client read the last reply
}

#[derive(Debug, PartialEq)]
pub enum Line {
    Text(String),
    TooLong,
    End,
}

/// Reads one `\n`-terminated line of at most `max` bytes.
pub fn read_line_capped<R: BufRead>(reader: &mut R, max: usize) -> io::Result<Line> {
    let mut buf = Vec::new();
    let read = reader.by_ref().take(max as u64 + 1).read_until(b'\n', &mut buf)?;
    if read == 0 {
        return Ok(Line::End);
    }
    if buf.last() == Some(&b'\n') {
        buf.pop();
        if buf.last() == Some(&b'\r') {
            buf.pop();
        }
        return Ok(Line::Text(String::from_utf8_lossy(&buf).into_owned()));
    }
    if buf.len() > max {
        return Ok(Line::TooLong);
    }
    Ok(Line::Text(String::from_utf8_lossy(&buf).into_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn splits_lines_and_strips_the_terminator() {
        let mut input = Cursor::new(b"one\r\ntwo\n".to_vec());
        assert_eq!(read_line_capped(&mut input, 100).unwrap(), Line::Text("one".into()));
        assert_eq!(read_line_capped(&mut input, 100).unwrap(), Line::Text("two".into()));
        assert_eq!(read_line_capped(&mut input, 100).unwrap(), Line::End);
    }

    #[test]
    fn a_line_longer_than_the_cap_is_rejected() {
        let mut input = Cursor::new(vec![b'a'; 50]);
        assert_eq!(read_line_capped(&mut input, 10).unwrap(), Line::TooLong);
    }

    #[test]
    fn a_line_exactly_at_the_cap_is_accepted() {
        let mut data = vec![b'a'; 10];
        data.push(b'\n');
        assert_eq!(read_line_capped(&mut Cursor::new(data), 10).unwrap(), Line::Text("a".repeat(10)));
    }

    #[test]
    fn a_last_line_without_terminator_is_still_read() {
        assert_eq!(read_line_capped(&mut Cursor::new(b"tail".to_vec()), 100).unwrap(), Line::Text("tail".into()));
    }
}
