// SPDX-License-Identifier: MIT
//! ZeroOptimize: reversible memory and power tweaks for the CardputerZero.
//!
//!   zeroptimize [--png OUT.png] [--root DIR]
//!
//! `--png` renders the first frame to a file and exits (no display, no keyboard). `--root DIR` reads /proc, /sys and the
//! tweak markers from DIR instead of `/` (a fake tree for screenshots); the helper still runs through sudo.

mod app;
mod fb;

use app::App;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use zeroptimize_core::input::{KeyRouter, Keypad, Routed};
use zeroptimize_ui::{screens, Canvas, Fonts, Lang, SCREEN_H, SCREEN_W};

fn arg_value(args: &[String], name: &str) -> Option<String> {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned()
}

fn fail(msg: &str) -> ! {
    eprintln!("zeroptimize: {msg}");
    std::process::exit(1)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let lang = Lang::from_code(&std::env::var("LANG").unwrap_or_default());
    let root = arg_value(&args, "--root").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("/"));
    let mut fonts = Fonts::load(lang).unwrap_or_else(|e| fail(&e));
    let mut app = App::new(root, App::real_helper(), lang);
    let mut canvas = Canvas::new(SCREEN_W, SCREEN_H, 0);
    let now = Instant::now();
    app.tick(now);

    if let Some(out) = arg_value(&args, "--png") {
        screens::render(&mut canvas, &fonts, &app.view(now));
        let r = zeroptimize_core::screenshot::write_png(Path::new(&out), &canvas.to_rgba(), SCREEN_W as u32, SCREEN_H as u32);
        if let Err(e) = r {
            fail(&e);
        }
        return;
    }

    let framebuffer = fb::Framebuffer::open(SCREEN_W as usize, SCREEN_H as usize).unwrap_or_else(|e| fail(&e));
    let mut keypads = Keypad::discover();
    if keypads.is_empty() {
        eprintln!("zeroptimize: no keyboard found in /dev/input (the screen still works)");
    }
    let mut router = KeyRouter::default();
    while !app.want_quit {
        let now = Instant::now();
        for kp in &mut keypads {
            for ev in kp.poll() {
                for r in router.on_event(ev, now) {
                    if let Routed::Down(key) = r {
                        app.on_key(key, now);
                    }
                }
            }
        }
        app.tick(now);
        if !fonts.serves(app.lang) {
            if let Ok(f) = Fonts::load(app.lang) {
                fonts = f;
            }
        }
        if app.take_dirty() {
            screens::render(&mut canvas, &fonts, &app.view(now));
            if let Err(e) = framebuffer.present(&canvas) {
                eprintln!("zeroptimize: framebuffer: {e}");
            }
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}
