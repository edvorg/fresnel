//! The other systems: the app runs there for the tests of CI only, with the fonts of egui.

use super::SystemFont;

pub(crate) fn ui_font() -> Option<SystemFont> {
    None
}

pub(crate) fn bold_font() -> Option<SystemFont> {
    None
}

pub(crate) fn wide_font() -> Option<SystemFont> {
    None
}
