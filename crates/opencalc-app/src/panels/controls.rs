//! Small controls shared by the panels.

use eframe::egui::Ui;

use crate::theme::Theme;
use crate::widgets;

/// A drop-down list of choices that fills its row; true when the choice changed.
pub fn combo<T: Copy + PartialEq>(
    ui: &mut Ui,
    theme: &Theme,
    salt: &str,
    value: &mut T,
    options: &[(T, String)],
) -> bool {
    widgets::choice(ui, theme, salt, value, options)
}
