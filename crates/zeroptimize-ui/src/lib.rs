// SPDX-License-Identifier: MIT
//! Software renderer of the ZeroOptimize screens (320x170): a pixel canvas, Noto text, a few widgets.
//! The look (Famicom frame, palette, canvas, fonts) is shared with ZeroTag and ZeroTier.

pub mod canvas;
pub mod font;
pub mod i18n;
pub mod screens;
pub mod style;
pub mod widgets;

pub use canvas::{Canvas, Rgb};
pub use font::Fonts;
pub use i18n::{Lang, Str};

pub const SCREEN_W: i32 = 320;
pub const SCREEN_H: i32 = 170;
