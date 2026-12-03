// SPDX-License-Identifier: MIT
//! Runs the root helper /usr/lib/zeroptimize/zeroptimize-apply <tweak> <apply|undo> through
//! `sudo -S`, with a password typed in the application. It runs on its own thread: the screen polls the job and shows
//! the helper's last line. No shell is involved and the password never
//! appears in an argument, an environment variable or a log; it is wiped as soon as it is handed to sudo.

use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};
use zeroize::Zeroize;

pub const HELPER: &str = "/usr/lib/zeroptimize/zeroptimize-apply";
const TIMEOUT: Duration = Duration::from_secs(600);

/// True when this process can never gain privileges (`NoNewPrivs`), as in the Gh0st OS app sandbox: sudo then fails.
pub fn no_new_privs() -> bool {
    std::fs::read_to_string("/proc/self/status").is_ok_and(|s| parse_no_new_privs(&s))
}

fn parse_no_new_privs(status: &str) -> bool {
    status.lines().any(|l| l.strip_prefix("NoNewPrivs:").is_some_and(|v| v.trim() == "1"))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Ok,
    PasswordRefused,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetupResult {
    pub status: Status,
    /// Last line printed by the helper (or the reason); never contains the password.
    pub message: String,
}

enum Msg {
    Line(String),
    Done(SetupResult),
}

/// A running (or finished) helper.
pub struct SetupJob {
    rx: Receiver<Msg>,
    /// Last line the helper printed so far (its progress).
    pub last_line: String,
    pub result: Option<SetupResult>,
}

impl SetupJob {
    /// Takes what the helper has printed since the last call; true when something changed.
    pub fn poll(&mut self) -> bool {
        let mut changed = false;
        while let Ok(m) = self.rx.try_recv() {
            changed = true;
            match m {
                Msg::Line(l) => self.last_line = l,
                Msg::Done(r) => self.result = Some(r),
            }
        }
        changed
    }
}

/// Runs `sudo -S -p "" HELPER <tweak> <action>`. The password (empty when sudo needs none) is wiped. `tweak` and `action`
/// are fixed identifiers from [`crate::tweaks`], never user text.
pub fn start(tweak: &str, action: &str, password: &mut String) -> SetupJob {
    let mut cmd = Command::new("sudo");
    cmd.args(["-S", "-p", "", HELPER, tweak, action]);
    start_command(cmd, password)
}

fn finished(status: Status, message: impl Into<String>) -> SetupResult {
    SetupResult { status, message: message.into() }
}

fn job_failed(password: &mut String, message: String) -> SetupJob {
    password.zeroize();
    let (tx, rx) = mpsc::channel();
    let _ = tx.send(Msg::Done(finished(Status::Failed, message)));
    SetupJob { rx, last_line: String::new(), result: None }
}

pub fn start_command(mut cmd: Command, password: &mut String) -> SetupJob {
    let (reader, writer) = match os_pipe::pipe() {
        Ok(p) => p,
        Err(e) => return job_failed(password, e.to_string()),
    };
    let writer_err = match writer.try_clone() {
        Ok(w) => w,
        Err(e) => return job_failed(password, e.to_string()),
    };
    cmd.env("LC_ALL", "C").stdin(Stdio::piped()).stdout(writer).stderr(writer_err);
    let spawned = cmd.spawn();
    drop(cmd); // closes our copies of the write end: the reader sees EOF when the child exits
    let mut child = match spawned {
        Ok(c) => c,
        Err(e) => {
            let m = if e.kind() == std::io::ErrorKind::NotFound { "sudo not found".into() } else { e.to_string() };
            return job_failed(password, m);
        }
    };
    let mut line = std::mem::take(password);
    line.push('\n');
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(line.as_bytes()); // the child may exit before reading: ignore EPIPE
    }
    line.zeroize();

    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let (chunks_tx, chunks) = mpsc::channel::<Vec<u8>>();
        let mut reader = reader;
        std::thread::spawn(move || {
            let mut buf = [0u8; 512];
            while let Ok(n) = reader.read(&mut buf) {
                if n == 0 || chunks_tx.send(buf[..n].to_vec()).is_err() {
                    break;
                }
            }
        });
        let deadline = Instant::now() + TIMEOUT;
        let (mut pending, mut all) = (Vec::<u8>::new(), String::new());
        let mut emit = |bytes: &mut Vec<u8>, flush: bool| {
            while let Some(i) = bytes.iter().position(|&b| b == b'\n').or(if flush && !bytes.is_empty() { Some(bytes.len()) } else { None }) {
                let l = String::from_utf8_lossy(&bytes[..i]).trim().to_owned();
                bytes.drain(..(i + 1).min(bytes.len()));
                if !l.is_empty() {
                    if all.len() < 4096 {
                        all.push_str(&l);
                        all.push('\n');
                    }
                    let _ = tx.send(Msg::Line(l));
                }
            }
        };
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                let _ = child.kill();
                let _ = child.wait();
                let _ = tx.send(Msg::Done(finished(Status::Failed, "timeout")));
                return;
            }
            match chunks.recv_timeout(left.min(Duration::from_millis(500))) {
                Ok(c) => {
                    pending.extend_from_slice(&c);
                    emit(&mut pending, false);
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => break,
            }
        }
        emit(&mut pending, true);
        let code = child.wait().ok().and_then(|s| s.code()).unwrap_or(-1);
        let last = all.trim_end().lines().last().unwrap_or("").to_owned();
        let result = if code == 0 {
            finished(Status::Ok, last)
        } else {
            const REFUSED: [&str; 6] =
                ["incorrect password", "Sorry", "a password is required", "no password was provided", "is not in the sudoers", "may not run sudo"];
            let status = if REFUSED.iter().any(|p| all.contains(p)) { Status::PasswordRefused } else { Status::Failed };
            finished(status, if code == 127 { "sudo not found".into() } else { last })
        };
        let _ = tx.send(Msg::Done(result));
    });
    SetupJob { rx, last_line: String::new(), result: None }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fake(script: &str) -> Command {
        let mut c = Command::new("sh");
        c.args(["-c", script, "--"]);
        c
    }

    fn wait(mut job: SetupJob) -> SetupJob {
        for _ in 0..200 {
            job.poll();
            if job.result.is_some() {
                return job;
            }
            std::thread::sleep(Duration::from_millis(25));
        }
        panic!("job did not finish");
    }

    const FAKE_SUDO: &str = r#"read p; if [ "$p" = "secret" ]; then echo "2/3 Installing"; echo "ZeroOptimize is ready."; \
        else echo "Sorry, try again." >&2; exit 1; fi"#;

    #[test]
    fn right_password_streams_progress_and_wipes_the_password() {
        let mut pw = String::from("secret");
        let job = wait(start_command(fake(FAKE_SUDO), &mut pw));
        assert_eq!(job.result, Some(finished(Status::Ok, "ZeroOptimize is ready.")));
        assert_eq!(job.last_line, "ZeroOptimize is ready.");
        assert!(pw.is_empty());
    }

    #[test]
    fn wrong_password_is_refused() {
        let mut pw = String::from("nope");
        let job = wait(start_command(fake(FAKE_SUDO), &mut pw));
        assert_eq!(job.result.unwrap().status, Status::PasswordRefused);
        assert!(pw.is_empty());
    }

    #[test]
    fn failures_missing_sudo_and_no_stdin_read() {
        let mut pw = String::from("x");
        assert_eq!(wait(start_command(fake("echo boom >&2; exit 3"), &mut pw)).result, Some(finished(Status::Failed, "boom")));
        let mut pw = String::from("x");
        let job = wait(start_command(Command::new("definitely-not-sudo-zeroptimize"), &mut pw));
        assert_eq!(job.result.unwrap().message, "sudo not found");
        assert!(pw.is_empty());
        let mut pw = String::new();
        assert_eq!(wait(start_command(fake("exit 0"), &mut pw)).result.unwrap().status, Status::Ok);
    }
}

#[cfg(test)]
mod sandbox_tests {
    #[test]
    fn the_flag_is_read_from_the_process_status() {
        assert!(super::parse_no_new_privs("Name:\tx\nNoNewPrivs:\t1\n"));
        assert!(!super::parse_no_new_privs("NoNewPrivs:\t0\n"));
        assert!(!super::parse_no_new_privs(""));
    }
}
