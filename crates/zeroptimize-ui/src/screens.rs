// SPDX-License-Identifier: MIT
//! The single screen of the app: live measurements, the list of tweaks and the overlays (confirmation, password).

use crate::i18n::{tr, Lang, Str};
use crate::style::*;
use crate::widgets::Painter;
use crate::{Canvas, Fonts, SCREEN_H, SCREEN_W};
use zeroptimize_core::metrics::Metrics;
use zeroptimize_core::tweaks::{State, Tweak};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Modal {
    None,
    /// Ask before applying (`apply`) or undoing the tweak.
    Confirm { tweak: Tweak, apply: bool },
    /// Ask before putting every applied tweak back to stock.
    ConfirmRestoreAll,
    /// Ask before restarting the device.
    ConfirmReboot,
}

/// The password prompt. The password itself never reaches the renderer: only its length.
pub struct AuthView<'a> {
    pub password_len: usize,
    pub busy: bool,
    /// In the sandbox, where sudo is blocked: the tweak and action to run from a terminal. No password is asked.
    pub command: Option<(&'a str, &'a str)>,
    /// Progress while busy, the error otherwise.
    pub message: Option<&'a str>,
}

pub struct View<'a> {
    pub lang: Lang,
    pub metrics: Metrics,
    /// Change of available RAM (MB) since the last applied/undone tweak, once measured.
    pub gained_mb: Option<i32>,
    pub tweaks: &'a [(Tweak, State)],
    pub selected: usize,
    pub reboot_pending: bool,
    pub auth: Option<AuthView<'a>>,
    pub banner: Option<(String, bool)>,
    pub modal: &'a Modal,
}

pub fn tweak_name(l: Lang, t: Tweak) -> &'static str {
    tr(l, match t {
        Tweak::Gpu => Str::TweakGpu,
        Tweak::Swap => Str::TweakSwap,
        Tweak::Services => Str::TweakServices,
        Tweak::Usb => Str::TweakUsb,
    })
}

pub fn tweak_desc(l: Lang, t: Tweak) -> &'static str {
    tr(l, match t {
        Tweak::Gpu => Str::TweakGpuDesc,
        Tweak::Swap => Str::TweakSwapDesc,
        Tweak::Services => Str::TweakServicesDesc,
        Tweak::Usb => Str::TweakUsbDesc,
    })
}

const ROW_H: i32 = 20;
const LIST_TOP: i32 = CONTENT_TOP + 38;

pub fn render(canvas: &mut Canvas, fonts: &Fonts, v: &View) {
    canvas.fill_rect(0, 0, SCREEN_W, SCREEN_H, BACKGROUND);
    let mut p = Painter { canvas, fonts };
    p.frame();
    let l = v.lang;
    if let Some(a) = &v.auth {
        return auth(&mut p, l, a);
    }
    let m = &v.metrics;
    let temp = m.temp_c.map(|t| format!("{t:.0}°C")).unwrap_or_default();
    p.bar(tr(l, Str::Title), &format!("{} {} MB", tr(l, Str::Free), m.mem_available_mb), &temp, !v.reboot_pending);
    p.lang_key(&temp, l.code());
    metrics(&mut p, l, v);

    for (i, (t, st)) in v.tweaks.iter().enumerate() {
        let y = LIST_TOP + i as i32 * ROW_H;
        let sel = i == v.selected;
        p.canvas.bordered(INSET + 4, y, INNER_W - 8, ROW_H - 2, if sel { SELECTED_ROW } else { SURFACE }, 2, if sel { ACCENT } else { BORDER });
        if sel {
            p.cursor(INSET + 8, y + 3);
        }
        p.text(tweak_name(l, *t), 10, true, TEXT, INSET + 22, y + 2, Some(INNER_W - 80));
        let (tag, color) = if *st == State::Applied { ("ON", OK) } else { ("OFF", DIM) };
        p.text_right(tag, 10, true, color, INSET + 14, y + 3);
    }

    let banner = v.banner.as_ref().map(|(m, e)| (m.as_str(), *e));
    match v.modal {
        Modal::None => {
            let applied = v.tweaks.get(v.selected).is_some_and(|(_, s)| *s == State::Applied);
            let enter = tr(l, if applied { Str::KeyUndo } else { Str::KeyApply });
            p.footer(&[("Ent", enter), ("R", tr(l, Str::KeyRestoreAll)), ("B", tr(l, Str::KeyReboot)), ("Esc", tr(l, Str::KeyExit))], banner);
        }
        Modal::Confirm { tweak, apply } => {
            confirm_box(&mut p, l, *tweak, *apply);
            p.footer(&[("Y", tr(l, Str::KeyConfirm)), ("Esc", tr(l, Str::KeyCancel))], banner);
        }
        Modal::ConfirmReboot => {
            let (x, y) = modal_box(&mut p, 56);
            p.paragraph(tr(l, Str::RebootAsk), 11, TEXT, x + 10, y + 8, 240);
            p.footer(&[("Y", tr(l, Str::KeyConfirm)), ("Esc", tr(l, Str::KeyCancel))], banner);
        }
        Modal::ConfirmRestoreAll => {
            let (x, y) = modal_box(&mut p, 56);
            p.paragraph(tr(l, Str::RestoreAllAsk), 11, TEXT, x + 10, y + 8, 240);
            p.footer(&[("Y", tr(l, Str::KeyConfirm)), ("Esc", tr(l, Str::KeyCancel))], banner);
        }
    }
}

/// RAM bar (used / total) and one line with swap, load, clock and the gain since the last change.
fn metrics(p: &mut Painter, l: Lang, v: &View) {
    let m = &v.metrics;
    let (x, y, w) = (INSET + 8, CONTENT_TOP + 5, INNER_W - 16);
    p.canvas.bordered(x, y, w, 12, BAR, 1, BORDER);
    if m.mem_total_mb > 0 {
        let used = (w - 4) * m.mem_used_mb() as i32 / m.mem_total_mb as i32;
        let high = m.mem_used_mb() * 100 / m.mem_total_mb > 80;
        p.rect(x + 2, y + 2, used.clamp(0, w - 4), 8, if high { ERROR } else { PRIMARY });
    }
    let mut line = format!("{} {} MB   {} {:.2}", tr(l, Str::Swap), m.swap_used_mb, tr(l, Str::Load), m.load1);
    if let Some(f) = m.cpu_mhz {
        line.push_str(&format!("   {f} MHz"));
    }
    p.text(&line, 9, false, DIM, x, y + 16, Some(w - 70));
    if let Some(g) = v.gained_mb {
        let s = format!("{}{} MB", if g >= 0 { "+" } else { "" }, g);
        p.text_right(&s, 9, true, if g >= 0 { OK } else { ERROR }, INSET + 8, y + 16);
    }
}

fn modal_box(p: &mut Painter, h: i32) -> (i32, i32) {
    let (w, x, y) = (280, (SCREEN_W - 280) / 2, CONTENT_TOP + 8);
    p.canvas.bordered(x, y, w, h, BAR, 2, PRIMARY);
    (x, y)
}

fn confirm_box(p: &mut Painter, l: Lang, t: Tweak, apply: bool) {
    let (x, y) = modal_box(p, 112);
    p.text(tr(l, if apply { Str::ApplyAsk } else { Str::UndoAsk }), 11, true, TEXT, x + 10, y + 6, Some(260));
    p.text(tweak_name(l, t), 10, true, PRIMARY, x + 10, y + 24, Some(260));
    let lines = p.paragraph(tweak_desc(l, t), 9, DIM, x + 10, y + 40, 260) as i32;
    let mut ny = y + 40 + lines * 12 + 2;
    if apply {
        p.text(tr(l, Str::StockNote), 9, false, OK, x + 10, ny, Some(260));
        ny += 12;
    }
    if t.needs_reboot() {
        p.text(tr(l, Str::RebootNeeded), 9, true, ERROR, x + 10, ny, Some(260));
    }
}

fn auth(p: &mut Painter, l: Lang, v: &AuthView) {
    let t = |s: Str| tr(l, s);
    p.bar(t(Str::Title), t(Str::AuthTitle), "", false);
    if let Some((tweak, action)) = v.command {
        p.paragraph(t(Str::SandboxTerminal), 10, TEXT, 14, CONTENT_TOP + 6, SCREEN_W - 28);
        p.canvas.bordered(14, 62, SCREEN_W - 28, 38, BAR, 2, ACCENT);
        p.text("sudo /usr/lib/zeroptimize/", 11, true, PRIMARY, 20, 66, Some(SCREEN_W - 44));
        p.text(&format!("zeroptimize-apply {tweak} {action}"), 11, true, PRIMARY, 20, 82, Some(SCREEN_W - 44));
        match v.message {
            Some(m) => {
                p.text(m, 10, false, ERROR, 14, 106, Some(SCREEN_W - 28));
            }
            None => {
                p.paragraph(t(Str::SandboxIsolation), 9, DIM, 14, 106, SCREEN_W - 28);
            }
        }
        p.footer(&[("Ent", t(Str::KeyCheck)), ("Esc", t(Str::KeyCancel))], None);
        return;
    }
    p.paragraph(t(Str::AuthText), 10, TEXT, 14, CONTENT_TOP + 6, SCREEN_W - 28);
    p.text(t(Str::Password), 9, false, DIM, 14, 86, Some(SCREEN_W - 28));
    p.canvas.bordered(14, 98, SCREEN_W - 28, 18, BAR, 2, if v.busy { BORDER } else { ACCENT });
    let stars = "*".repeat(v.password_len) + if v.busy { "" } else { "_" };
    p.text(&stars, 12, true, TEXT, 20, 100, Some(SCREEN_W - 44));
    match (v.busy, v.message) {
        (true, m) => {
            p.text(t(Str::Busy), 9, false, PRIMARY, 14, 119, Some(SCREEN_W - 28));
            if let Some(m) = m {
                p.text(m, 9, false, DIM, 14, 131, Some(SCREEN_W - 28));
            }
        }
        (false, Some(m)) => {
            p.text(m, 10, false, ERROR, 14, 120, Some(SCREEN_W - 28));
        }
        _ => {}
    }
    p.footer(&[("Ent", t(Str::KeyOk)), ("Esc", t(Str::KeyCancel))], None);
}

#[cfg(test)]
mod tests {
    use super::*;
    use zeroptimize_core::tweaks::ALL;

    #[test]
    fn every_screen_renders_in_every_language() {
        let (Ok(ja), Ok(zh)) = (Fonts::load(Lang::Ja), Fonts::load(Lang::Zh)) else { return }; // skipped without Noto CJK
        let tweaks: Vec<_> = ALL.iter().enumerate().map(|(i, t)| (*t, if i % 2 == 0 { State::Applied } else { State::NotApplied })).collect();
        let metrics = Metrics { mem_total_mb: 352, mem_available_mb: 127, swap_used_mb: 110, load1: 0.4, temp_c: Some(36.4), cpu_mhz: Some(1000) };
        let modals = [
            Modal::None,
            Modal::ConfirmRestoreAll,
            Modal::ConfirmReboot,
            Modal::Confirm { tweak: Tweak::Gpu, apply: true },
            Modal::Confirm { tweak: Tweak::Services, apply: false },
        ];
        for modal in &modals {
            for lang in [Lang::Fr, Lang::En, Lang::Ja, Lang::Zh] {
                for gained in [None, Some(42), Some(-3)] {
                    let mut c = Canvas::new(SCREEN_W, SCREEN_H, 0);
                    let f = if lang == Lang::Zh { &zh } else { &ja };
                    let v = View { lang, metrics, gained_mb: gained, tweaks: &tweaks, selected: 1, reboot_pending: true, auth: None, banner: None, modal };
                    render(&mut c, f, &v);
                    for (busy, message) in [(false, None), (true, Some("gpu_mem=64 written")), (false, Some("Password refused"))] {
                        let v2 = View { auth: Some(AuthView { password_len: 4, busy, command: None, message }), lang, metrics, gained_mb: gained, tweaks: &tweaks, selected: 1, reboot_pending: true, banner: None, modal };
                        render(&mut c, f, &v2);
                        let v3 = View { auth: Some(AuthView { password_len: 0, busy: false, command: Some(("services", "apply")), message }), ..v2 };
                        render(&mut c, f, &v3);
                    }
                }
            }
        }
    }
}
