// SPDX-License-Identifier: MIT
//! The list of tweaks and how the (unprivileged) app tells whether one is applied.
//!
//! The root helper (`packaging/zeroptimize-apply`) does the work and records every applied tweak as a marker file
//! `/var/lib/zeroptimize/<id>` that holds what it changed (so `undo` can restore it). The directory is world readable:
//! the app only checks that the marker exists, it never needs root to display the state.
//!
//! Ideas come from the public description of cardputer-optimize (xnohat); nothing is copied from it.

use std::path::Path;

pub const STATE_DIR: &str = "var/lib/zeroptimize";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tweak {
    /// `gpu_mem` in the boot config: give unused graphics memory back to Linux (reboot needed).
    Gpu,
    /// Compressed swap (zram) and a higher `vm.swappiness`.
    Swap,
    /// Stop background services nobody uses on a handheld.
    Services,
    /// Let an idle USB network adapter sleep.
    Usb,
}

pub const ALL: [Tweak; 4] = [Tweak::Gpu, Tweak::Swap, Tweak::Services, Tweak::Usb];

impl Tweak {
    /// Stable identifier: the helper's argument and the marker's file name. Never user text.
    pub fn id(self) -> &'static str {
        match self {
            Tweak::Gpu => "gpu",
            Tweak::Swap => "swap",
            Tweak::Services => "services",
            Tweak::Usb => "usb",
        }
    }

    pub fn from_id(id: &str) -> Option<Tweak> {
        ALL.into_iter().find(|t| t.id() == id)
    }

    /// Whether applying it only takes effect after a reboot.
    pub fn needs_reboot(self) -> bool {
        matches!(self, Tweak::Gpu)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Applied,
    NotApplied,
}

/// Reads the marker under `root` ("/" on the device).
pub fn state(root: &Path, t: Tweak) -> State {
    if root.join(STATE_DIR).join(t.id()).is_file() {
        State::Applied
    } else {
        State::NotApplied
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_round_trip_and_are_unique() {
        for t in ALL {
            assert_eq!(Tweak::from_id(t.id()), Some(t));
        }
        let mut ids: Vec<_> = ALL.iter().map(|t| t.id()).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), ALL.len());
        assert_eq!(Tweak::from_id("../etc/passwd"), None);
    }

    #[test]
    fn state_follows_the_marker() {
        let d = tempfile::tempdir().unwrap();
        assert_eq!(state(d.path(), Tweak::Swap), State::NotApplied);
        std::fs::create_dir_all(d.path().join(STATE_DIR)).unwrap();
        std::fs::write(d.path().join(STATE_DIR).join("swap"), "orig").unwrap();
        assert_eq!(state(d.path(), Tweak::Swap), State::Applied);
        assert_eq!(state(d.path(), Tweak::Gpu), State::NotApplied);
    }
}
