// SPDX-License-Identifier: MIT
//! Application state: tweak list, confirmation, password prompt, the root helper job and the before/after measure.

use std::path::PathBuf;
use std::time::{Duration, Instant};
use zeroize::Zeroize;
use zeroptimize_core::input::Key;
use zeroptimize_core::metrics::{read_metrics, Metrics};
use zeroptimize_core::setup::{self, SetupJob, Status};
use zeroptimize_core::tweaks::{self, State, Tweak};
use zeroptimize_ui::i18n::{tr, Lang, Str};
use zeroptimize_ui::screens::{AuthView, Modal, View};

pub const REFRESH: Duration = Duration::from_secs(2);
pub const BANNER: Duration = Duration::from_secs(3);
/// Wait this long after a change before measuring its effect (services need a moment to release memory).
pub const SETTLE: Duration = Duration::from_secs(3);

/// Starts the root helper: `(tweak id or "all", action, password)`. The real one runs `sudo`; tests use a fake shell.
pub type Helper = Box<dyn Fn(&str, &str, &mut String) -> SetupJob>;

struct Auth {
    tweak: String,
    action: &'static str,
    password: String,
    job: Option<SetupJob>,
    message: Option<String>,
    before: Metrics,
}

pub struct App {
    root: PathBuf,
    helper: Helper,
    pub lang: Lang,
    /// Gh0st OS sandbox: sudo is blocked, the commands are to be typed in a terminal.
    pub sandboxed: bool,
    pub metrics: Metrics,
    pub tweaks: Vec<(Tweak, State)>,
    pub selected: usize,
    pub modal: Modal,
    auth: Option<Auth>,
    /// (metrics before the change, when the helper finished): measured again after `SETTLE`.
    measuring: Option<(Metrics, Instant)>,
    pub gained_mb: Option<i32>,
    pub reboot_pending: bool,
    banner: Option<(String, bool, Instant)>,
    last_refresh: Option<Instant>,
    dirty: bool,
    pub want_quit: bool,
}

impl App {
    pub fn new(root: PathBuf, helper: Helper, lang: Lang) -> Self {
        let mut a = Self {
            metrics: read_metrics(&root),
            tweaks: Vec::new(),
            root,
            helper,
            lang,
            sandboxed: false,
            selected: 0,
            modal: Modal::None,
            auth: None,
            measuring: None,
            gained_mb: None,
            reboot_pending: false,
            banner: None,
            last_refresh: None,
            dirty: true,
            want_quit: false,
        };
        a.reload_states();
        a
    }

    pub fn real_helper() -> Helper {
        Box::new(|tweak, action, pw| setup::start(tweak, action, pw))
    }

    fn reload_states(&mut self) {
        self.tweaks = tweaks::ALL.iter().map(|t| (*t, tweaks::state(&self.root, *t))).collect();
    }

    pub fn take_dirty(&mut self) -> bool {
        std::mem::take(&mut self.dirty)
    }

    pub fn view(&self, now: Instant) -> View<'_> {
        View {
            lang: self.lang,
            metrics: self.metrics,
            gained_mb: self.gained_mb,
            tweaks: &self.tweaks,
            selected: self.selected,
            reboot_pending: self.reboot_pending,
            auth: self.auth.as_ref().map(|a| AuthView {
                password_len: a.password.chars().count(),
                busy: a.job.is_some(),
                command: self.sandboxed.then(|| (a.tweak.as_str(), a.action)),
                message: a.job.as_ref().map(|j| j.last_line.as_str()).filter(|l| !l.is_empty()).or(a.message.as_deref()),
            }),
            banner: self.banner.as_ref().filter(|b| now.duration_since(b.2) < BANNER).map(|b| (b.0.clone(), b.1)),
            modal: &self.modal,
        }
    }

    fn say(&mut self, msg: &str, error: bool, now: Instant) {
        self.banner = Some((msg.to_owned(), error, now));
        self.dirty = true;
    }

    fn open_auth(&mut self, tweak: &str, action: &'static str) {
        self.auth = Some(Auth { tweak: tweak.to_owned(), action, password: String::new(), job: None, message: None, before: self.metrics });
        self.dirty = true;
    }

    fn close_auth(&mut self) {
        if let Some(mut a) = self.auth.take() {
            a.password.zeroize();
        }
        self.dirty = true;
    }

    /// A change is being made.
    pub fn working(&self) -> bool {
        self.auth.as_ref().is_some_and(|a| a.job.is_some())
    }

    /// The change asked for has been made.
    fn applied(&mut self, id: &str, action: &str, before: Metrics, gpu_was_applied: bool, now: Instant) {
        self.close_auth();
        self.reload_states();
        if id == "gpu" || (id == "all" && gpu_was_applied) {
            self.reboot_pending = true;
        }
        let msg = match (id, action) {
            ("all", _) => tr(self.lang, Str::RestoredAll),
            (_, "apply") => tr(self.lang, Str::Applied),
            _ => tr(self.lang, Str::Undone),
        };
        self.say(msg, false, now);
        self.measuring = Some((before, now));
    }

    /// In the sandbox, once the command has been typed in the terminal: looks whether it did its work.
    fn check_terminal_change(&mut self, now: Instant) {
        let Some(a) = self.auth.as_ref() else { return };
        let (id, action, before) = (a.tweak.clone(), a.action, a.before);
        if id == "reboot" {
            return self.close_auth();
        }
        let gpu_was_applied = self.tweaks.iter().any(|(t, st)| *t == Tweak::Gpu && *st == State::Applied);
        let want = if action == "apply" { State::Applied } else { State::NotApplied };
        let done = tweaks::ALL.iter().filter(|t| id == "all" || t.id() == id).all(|t| tweaks::state(&self.root, *t) == want);
        if done {
            self.applied(&id, action, before, gpu_was_applied, now);
        } else if let Some(a) = self.auth.as_mut() {
            a.message = Some(tr(self.lang, Str::NotYet).to_owned());
        }
    }

    fn poll_job(&mut self, now: Instant) {
        let Some(a) = self.auth.as_mut() else { return };
        let Some(job) = a.job.as_mut() else { return };
        if job.poll() {
            self.dirty = true;
        }
        let Some(result) = job.result.clone() else { return };
        a.job = None;
        match result.status {
            Status::Ok => {
                let (id, action, before) = (a.tweak.clone(), a.action, a.before);
                if id == "reboot" {
                    self.close_auth();
                    self.say(tr(self.lang, Str::Rebooting), false, now);
                    return;
                }
                let gpu_was_applied = self.tweaks.iter().any(|(t, st)| *t == Tweak::Gpu && *st == State::Applied);
                self.applied(&id, action, before, gpu_was_applied, now);
            }
            Status::PasswordRefused => a.message = Some(tr(self.lang, Str::BadPassword).to_owned()),
            Status::Failed => a.message = Some(result.message),
        }
        self.dirty = true;
    }

    fn on_auth_key(&mut self, key: Key, now: Instant) {
        if self.sandboxed {
            match key {
                Key::Esc => self.close_auth(),
                Key::Enter => self.check_terminal_change(now),
                _ => {}
            }
            return;
        }
        let Some(a) = self.auth.as_mut() else { return };
        if a.job.is_some() {
            return; // running: cancelling would leave a half-applied change
        }
        match key {
            Key::Esc => self.close_auth(),
            Key::Backspace => {
                a.password.pop();
            }
            Key::Char(c) if (' '..='~').contains(&c) && a.password.len() < 64 => a.password.push(c),
            Key::Enter => {
                a.message = None;
                a.before = self.metrics;
                a.job = Some((self.helper)(&a.tweak, a.action, &mut a.password)); // wipes the password
            }
            _ => {}
        }
    }

    pub fn tick(&mut self, now: Instant) {
        self.poll_job(now);
        if let Some((before, t)) = self.measuring {
            if now.duration_since(t) >= SETTLE {
                self.metrics = read_metrics(&self.root);
                self.gained_mb = Some(self.metrics.mem_available_mb as i32 - before.mem_available_mb as i32);
                self.measuring = None;
                self.dirty = true;
            }
        }
        if self.auth.is_none() && self.last_refresh.map_or(true, |t| now.duration_since(t) >= REFRESH) {
            self.last_refresh = Some(now);
            let m = read_metrics(&self.root);
            if m != self.metrics {
                self.metrics = m;
                self.dirty = true;
            }
        }
        if self.banner.as_ref().is_some_and(|b| now.duration_since(b.2) >= BANNER) {
            self.banner = None;
            self.dirty = true;
        }
    }

    pub fn on_key(&mut self, key: Key, now: Instant) {
        self.dirty = true;
        if self.auth.is_some() {
            return self.on_auth_key(key, now);
        }
        match self.modal.clone() {
            Modal::None => match key {
                Key::Esc => self.want_quit = true,
                Key::Up => self.selected = self.selected.saturating_sub(1),
                Key::Down => self.selected = (self.selected + 1).min(self.tweaks.len().saturating_sub(1)),
                Key::F2 => self.lang = self.lang.next(),
                Key::Enter => {
                    if let Some((t, st)) = self.tweaks.get(self.selected).copied() {
                        self.modal = Modal::Confirm { tweak: t, apply: st == State::NotApplied };
                    }
                }
                Key::Char('b') | Key::Char('B') => self.modal = Modal::ConfirmReboot,
                Key::Char('r') | Key::Char('R') => {
                    if self.tweaks.iter().any(|(_, s)| *s == State::Applied) {
                        self.modal = Modal::ConfirmRestoreAll;
                    } else {
                        self.say(tr(self.lang, Str::NothingToRestore), false, now);
                    }
                }
                _ => {}
            },
            Modal::Confirm { tweak, apply } => match key {
                Key::Esc | Key::Char('n') | Key::Char('N') => self.modal = Modal::None,
                Key::Enter | Key::Char('y') | Key::Char('Y') | Key::Char('o') | Key::Char('O') => {
                    self.modal = Modal::None;
                    self.open_auth(tweak.id(), if apply { "apply" } else { "undo" });
                }
                _ => {}
            },
            Modal::ConfirmReboot => match key {
                Key::Esc | Key::Char('n') | Key::Char('N') => self.modal = Modal::None,
                Key::Enter | Key::Char('y') | Key::Char('Y') | Key::Char('o') | Key::Char('O') => {
                    self.modal = Modal::None;
                    self.open_auth("reboot", "now");
                }
                _ => {}
            },
            Modal::ConfirmRestoreAll => match key {
                Key::Esc | Key::Char('n') | Key::Char('N') => self.modal = Modal::None,
                Key::Enter | Key::Char('y') | Key::Char('Y') | Key::Char('o') | Key::Char('O') => {
                    self.modal = Modal::None;
                    self.open_auth("all", "undo");
                }
                _ => {}
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::process::Command;

    /// A fake helper: checks the password "pw" and, like the real one, writes/removes the marker of the tweak.
    fn fake_helper(root: PathBuf) -> Helper {
        Box::new(move |tweak, action, pw| {
            let dir = root.join(tweaks::STATE_DIR);
            let script = format!(
                r#"read p; [ "$p" = pw ] || {{ echo "Sorry, try again." >&2; exit 1; }}
mkdir -p {d}; t={t}; a={a}
if [ "$t" = all ]; then rm -f {d}/*; elif [ "$a" = apply ]; then echo old > {d}/$t; else rm -f {d}/$t; fi
echo "$t $a" > {d}/last; echo done-$t-$a"#,
                d = dir.display(),
                t = tweak,
                a = action
            );
            let mut c = Command::new("sh");
            c.args(["-c", &script, "--"]);
            setup::start_command(c, pw)
        })
    }

    fn app(dir: &std::path::Path) -> App {
        fs::create_dir_all(dir.join("proc")).unwrap();
        fs::write(dir.join("proc/meminfo"), "MemTotal: 361472 kB\nMemAvailable: 130000 kB\nSwapTotal: 0 kB\nSwapFree: 0 kB\n").unwrap();
        App::new(dir.to_path_buf(), fake_helper(dir.to_path_buf()), Lang::En)
    }

    fn type_pw(a: &mut App, s: &str, now: Instant) {
        for c in s.chars() {
            a.on_key(Key::Char(c), now);
        }
    }

    fn wait(a: &mut App, mut now: Instant) -> Instant {
        for _ in 0..200 {
            a.tick(now);
            if a.auth.is_none() {
                return now;
            }
            std::thread::sleep(Duration::from_millis(25));
            now += Duration::from_millis(25);
        }
        panic!("helper did not finish");
    }

    #[test]
    fn apply_then_back_to_stock_one_by_one() {
        let d = tempfile::tempdir().unwrap();
        let mut a = app(d.path());
        let mut now = Instant::now();
        assert!(a.tweaks.iter().all(|(_, s)| *s == State::NotApplied));

        a.on_key(Key::Enter, now); // asks to apply the first tweak (gpu)
        assert_eq!(a.modal, Modal::Confirm { tweak: Tweak::Gpu, apply: true });
        a.on_key(Key::Char('y'), now);
        assert!(a.view(now).auth.is_some());
        type_pw(&mut a, "pw", now);
        a.on_key(Key::Enter, now);
        now = wait(&mut a, now);
        assert_eq!(a.tweaks[0].1, State::Applied);
        assert!(a.reboot_pending, "gpu_mem needs a reboot");

        // the same key now offers the way back
        a.on_key(Key::Enter, now);
        assert_eq!(a.modal, Modal::Confirm { tweak: Tweak::Gpu, apply: false });
        a.on_key(Key::Char('y'), now);
        type_pw(&mut a, "pw", now);
        a.on_key(Key::Enter, now);
        wait(&mut a, now);
        assert_eq!(a.tweaks[0].1, State::NotApplied);
    }

    #[test]
    fn restore_all_puts_every_tweak_back() {
        let d = tempfile::tempdir().unwrap();
        let mut a = app(d.path());
        let now = Instant::now();
        a.on_key(Key::Char('r'), now);
        assert_eq!(a.modal, Modal::None, "nothing to restore: no question");
        assert!(a.view(now).banner.is_some());

        fs::create_dir_all(d.path().join(tweaks::STATE_DIR)).unwrap();
        for t in ["swap", "usb"] {
            fs::write(d.path().join(tweaks::STATE_DIR).join(t), "old").unwrap();
        }
        a.reload_states();
        a.on_key(Key::Char('r'), now);
        assert_eq!(a.modal, Modal::ConfirmRestoreAll);
        a.on_key(Key::Enter, now);
        type_pw(&mut a, "pw", now);
        a.on_key(Key::Enter, now);
        wait(&mut a, now);
        assert!(a.tweaks.iter().all(|(_, s)| *s == State::NotApplied));
    }

    #[test]
    fn reboot_asks_twice_then_runs_the_helper() {
        let d = tempfile::tempdir().unwrap();
        let mut a = app(d.path());
        let mut now = Instant::now();
        a.on_key(Key::Char('b'), now);
        assert_eq!(a.modal, Modal::ConfirmReboot);
        a.on_key(Key::Esc, now);
        assert_eq!(a.modal, Modal::None);
        assert!(!d.path().join(tweaks::STATE_DIR).join("last").exists(), "cancelling runs nothing");
        a.on_key(Key::Char('B'), now);
        a.on_key(Key::Char('y'), now);
        type_pw(&mut a, "pw", now);
        a.on_key(Key::Enter, now);
        now = wait(&mut a, now);
        assert_eq!(fs::read_to_string(d.path().join(tweaks::STATE_DIR).join("last")).unwrap().trim(), "reboot now");
        assert!(a.view(now).banner.is_some_and(|b| !b.1));
        assert!(a.tweaks.iter().all(|(_, s)| *s == State::NotApplied));
    }

    #[test]
    fn wrong_password_keeps_the_prompt_and_nothing_changes() {
        let d = tempfile::tempdir().unwrap();
        let mut a = app(d.path());
        let mut now = Instant::now();
        a.on_key(Key::Down, now);
        a.on_key(Key::Enter, now);
        a.on_key(Key::Enter, now);
        type_pw(&mut a, "nope", now);
        a.on_key(Key::Enter, now);
        for _ in 0..100 {
            a.tick(now);
            if a.view(now).auth.is_some_and(|v| !v.busy && v.message.is_some()) {
                break;
            }
            std::thread::sleep(Duration::from_millis(25));
            now += Duration::from_millis(25);
        }
        let v = a.view(now);
        assert_eq!(v.auth.unwrap().message, Some("Password refused"));
        assert!(a.tweaks.iter().all(|(_, s)| *s == State::NotApplied));
        a.on_key(Key::Esc, now); // leaves the prompt, does not quit
        assert!(a.view(now).auth.is_none() && !a.want_quit);
    }

    #[test]
    fn the_gain_is_measured_after_the_settle_delay() {
        let d = tempfile::tempdir().unwrap();
        let mut a = app(d.path());
        let mut now = Instant::now();
        a.on_key(Key::Down, now);
        a.on_key(Key::Down, now); // services
        a.on_key(Key::Enter, now);
        a.on_key(Key::Enter, now);
        type_pw(&mut a, "pw", now);
        a.on_key(Key::Enter, now);
        now = wait(&mut a, now);
        assert_eq!(a.gained_mb, None);
        fs::write(d.path().join("proc/meminfo"), "MemTotal: 361472 kB\nMemAvailable: 150000 kB\nSwapTotal: 0 kB\nSwapFree: 0 kB\n").unwrap();
        a.tick(now + SETTLE);
        assert_eq!(a.gained_mb, Some(20)); // 150000/1024 - 130000/1024 = 146 - 126
    }

    #[test]
    fn esc_quits_only_from_the_list_and_f2_cycles_the_language() {
        let d = tempfile::tempdir().unwrap();
        let mut a = app(d.path());
        let now = Instant::now();
        a.on_key(Key::F2, now);
        assert_eq!(a.lang, Lang::Ja);
        a.on_key(Key::Enter, now);
        a.on_key(Key::Esc, now);
        assert!(!a.want_quit);
        a.on_key(Key::Esc, now);
        assert!(a.want_quit);
    }

    #[test]
    fn in_the_sandbox_the_command_is_shown_and_enter_checks_that_it_was_run() {
        let d = tempfile::tempdir().unwrap();
        let mut a = app(d.path());
        a.sandboxed = true;
        let now = Instant::now();
        a.on_key(Key::Enter, now);
        a.on_key(Key::Char('y'), now);
        assert_eq!(a.view(now).auth.and_then(|v| v.command), Some(("gpu", "apply")));
        type_pw(&mut a, "pw", now);
        a.on_key(Key::Enter, now); // nothing has been run yet
        assert!(a.view(now).auth.is_some_and(|v| v.password_len == 0 && v.message.is_some()));
        fs::create_dir_all(d.path().join(tweaks::STATE_DIR)).unwrap();
        fs::write(d.path().join(tweaks::STATE_DIR).join("gpu"), "old").unwrap();
        a.on_key(Key::Enter, now);
        assert!(a.view(now).auth.is_none() && a.reboot_pending);
        assert_eq!(a.tweaks[0].1, State::Applied);
    }
}
