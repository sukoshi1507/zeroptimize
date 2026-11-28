# ZeroOptimize - working notes (created 2026-11-27)

Rust app for the CardputerZero (same layout and look as ../zerotier and ../zerotag: Cargo workspace, crates `zeroptimize-core/ui/app`,
software-rendered 320x170 UI, fr/en/ja/zh). It optimises memory/CPU/power with reversible tweaks and shows before/after measurements.
Inspired by xnohat/optimize-cardputer-zero (script kept in `reference/`, git-ignored, NO licence seen: write everything from scratch,
use only the ideas and numbers measured here, never paste code from it). Never put the device address in committed files.

## Status (2026-11-28)
- Host side DONE, 31 tests green (`mise x rust@stable -- cargo test --release --offline`): `zeroptimize-core` (metrics, tweaks + marker
  state, sudo helper runner, input, screenshot), `zeroptimize-ui` (one screen: RAM bar + swap/load/MHz + gain line, 4 tweak rows with
  ON/OFF, confirm / restore-all / password overlays, fr/en/ja/zh), `zeroptimize-app` (binary `zeroptimize`, `--png OUT --root DIR`).
- USER REQUIREMENT: every modified item can be put back to stock: Enter on an ON tweak = "undo" (confirm + password), R = restore ALL
  (`zeroptimize-apply all undo`). The helper records the original value in /var/lib/zeroptimize/<tweak> before touching anything.
- Tweaks v0.1 (chosen from the device probe): gpu (gpu_mem 128 -> 64, reboot, camera caveat), swap (swappiness 60 -> 100),
  services (allow-list avahi, rpcbind, nfs-blkmap, apt-daily*, man-db timer), usb (autosuspend of the 0fe6:9900 LAN adapter + udev rule).
  CPU governor dropped (ondemand, min = max = 1 GHz: nothing to gain). The desktop (lightdm/labwc/wf-panel/pcmanfm, ~100 MB) is a
  possible later tweak: APPLaunch is a plain user service (no dependency on the graphical session) but it must be tested by the user.
- Helper `packaging/zeroptimize-apply` tested on a fake root (`ZEROPTIMIZE_ROOT`): apply twice, undo, restore-all, bad input.
- PUBLISHED 2026-11-28: repo https://github.com/sukoshi1507/zeroptimize (public, main = first commit), release v0.1.0 with
  ZeroOptimize_0.1.0_rev1_arm64.deb (package `zeroptimize`, bin /usr/bin/zeroptimize, helper /usr/lib/zeroptimize/zeroptimize-apply),
  logo added to ../zerostack-logos (violet gauge, `make_logos.py`). Installed on the device with apt (dpkg -V clean); the helper was tested
  on the device through sudo (swap, services +21 MB RAM, usb: applied and undone, state identical, state dir removed afterwards).
- NOT done: the on-screen UI on the real keyboard (the user tests it from APPLaunch), the gpu tweak on hardware (reboot + camera check),
  the store submission (`czdev publish`, share_code ZOPT unchecked, see ../zerotag/CLAUDE.md for the procedure), the desktop tweak.
- Build: `mise x rust@stable -- packaging/build-deb.sh`; publish a new version: bump `version` in Cargo.toml AND app-builder.json.

## Device facts (probed read-only 2026-11-28; ask the user for the address)
- Raspberry Pi Compute Module 0 Rev 1.0, Debian 13 trixie, kernel 6.18.39+rpt-rpi-v8, 4 cores, 512 MB total / MemTotal 361 MB,
  CmaTotal 64 MB, passwordless sudo for the user. No swapon/sysctl/iw/lsusb binaries in the default PATH of a non-login ssh shell
  (read /proc and /sys directly instead).
- /boot/firmware/config.txt has `gpu_mem=128`, `dtoverlay=vc4-kms-v3d,cma-64`, imx219 camera overlay (check the camera before lowering gpu_mem).
- zram swap already exists (/dev/zram0, ~360 MB, /etc/rpi/swap.conf); governor `ondemand` at 1000 MHz (min = max), temp ~36 C idle.
- It runs a DESKTOP: graphical.target, lightdm, labwc, wf-panel-pi, pcmanfm (~100 MB together), plus user services APPLaunch,
  pipewire/wireplumber, zeroclaw, and system services meshzero, zerotier-one (the user's own: NEVER touch them).
- Candidate background services (small RSS each): avahi-daemon, bluetooth, rpcbind, nfs-blkmap, udisks2, accounts-daemon.
- USB LAN adapter 0fe6:9900 present (autosuspend tweak is relevant).
- Second probe: swap.conf is empty sections (defaults), vm.swappiness 60, zram 369 MB zstd (110 MB used), USB LAN control=on with
  autosuspend 2000 ms, wlan0 power control auto, APPLaunch.service has no dependency on the desktop.

## Rules
- Hardware tests need the user (see memory): applying a tweak changes the device, always ask first; reboot-needed tweaks (gpu_mem) too.
- Every tweak stores what it changed in its marker file so `undo` restores it; services use an allow-list, never a deny-list.
