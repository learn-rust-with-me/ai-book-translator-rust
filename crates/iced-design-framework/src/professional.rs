//! Professional desktop preset. The JSON files are the single source of truth.
use crate::runtime_design::{self, Tokens};
use iced::{
    widget::{button as iced_button, container, text_input},
    Border, Color, Font, Shadow,
};
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

pub const BASE_JSON: &str = include_str!("../../../design-tokens.json");
pub const UI_JSON: &str = include_str!("../../../designs/desktop-ui-tokens.json");

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mode {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Accent {
    #[default]
    Jade,
    Indigo,
    Clay,
}

/// Preferences are independent of imported themes. Resolve a copy of the
/// preset for rendering, never insert it into the user's theme registry.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Appearance {
    pub mode: Mode,
    pub accent: Accent,
    pub compact: bool,
    pub list: bool,
}

impl Appearance {
    pub fn palette(self, system_dark: bool) -> Tokens {
        let dark = match self.mode {
            Mode::System => system_dark,
            Mode::Dark => true,
            Mode::Light => false,
        };
        let mut t = tokens();
        if dark {
            t.background = 0x131b1d;
            t.surface = 0x1c2527;
            t.input = t.surface;
            t.ink = 0xf0f4ef;
            t.success = 0x80d8af;
            t.danger = 0xf2a298;
            t.border = 0x728788;
            t.button_ink = 0x0a302c;
        }
        t.primary = match (self.accent, dark) {
            (Accent::Jade, false) => t.primary,
            (Accent::Jade, true) => 0x81d8c1,
            (Accent::Indigo, false) => 0x4059a3,
            (Accent::Indigo, true) => 0xa8c2ff,
            (Accent::Clay, false) => 0x9d432c,
            (Accent::Clay, true) => 0xefaa86,
        };
        t
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UiTokens {
    pub schema_version: u16,
    pub muted: String,
    pub divider: String,
    pub focus: String,
    pub primary_hover: String,
    pub primary_pressed: String,
    pub secondary_hover: String,
    pub danger_hover: String,
    pub disabled_surface: String,
    pub disabled_text: String,
    pub success_surface: String,
    pub warning: String,
    pub warning_surface: String,
    pub danger_surface: String,
    pub info_surface: String,
    pub selection: String,
    pub sidebar_width: u16,
    pub page_padding: u16,
    pub card_padding: u16,
    pub button_height: u16,
    pub input_padding: u16,
    pub body_size: u16,
    pub small_size: u16,
    pub section_size: u16,
    pub metric_size: u16,
    pub progress_height: u16,
    pub window_width: u16,
    pub window_height: u16,
    pub min_window_width: u16,
    pub min_window_height: u16,
    pub library_cover_width: u16,
    pub library_cover_height: u16,
    pub library_cover_area: u16,
    pub library_card_padding: u16,
    pub library_card_width: u16,
    pub library_grid_gap: u16,
    pub workspace_preview_height: u16,
    pub workspace_editor_height: u16,
    pub workspace_glossary_height: u16,
}

pub fn tokens() -> Tokens {
    static BASE: OnceLock<Tokens> = OnceLock::new();
    *BASE.get_or_init(|| {
        runtime_design::parse(BASE_JSON, false).expect("valid bundled design-tokens.json")
    })
}

pub fn ui() -> &'static UiTokens {
    static UI: OnceLock<UiTokens> = OnceLock::new();
    UI.get_or_init(|| serde_json::from_str(UI_JSON).expect("valid bundled desktop-ui-tokens.json"))
}

pub fn color(value: &str) -> Color {
    assert!(value.len() == 7 && value.starts_with('#'));
    runtime_design::rgb(u32::from_str_radix(&value[1..], 16).expect("bundled RGB token"))
}

fn stroke(c: Color, width: f32, radius: u16) -> Border {
    Border {
        color: c,
        width,
        radius: (radius as f32).into(),
    }
}

pub fn heading_font() -> Font {
    Font {
        weight: iced::font::Weight::Semibold,
        ..tokens().headline_font.font()
    }
}

pub fn panel(emphasized: bool) -> container::Style {
    let t = tokens();
    container::Style {
        snap: true,
        text_color: Some(runtime_design::rgb(t.ink)),
        background: Some(runtime_design::rgb(t.surface).into()),
        border: stroke(
            if emphasized {
                runtime_design::rgb(t.primary)
            } else {
                color(&ui().divider)
            },
            1.0,
            t.card_radius,
        ),
        shadow: Shadow::default(),
    }
}

pub fn button(primary: bool, destructive: bool, status: iced_button::Status) -> iced_button::Style {
    let t = tokens();
    let u = ui();
    let ink = runtime_design::rgb(t.ink);
    let accent = runtime_design::rgb(t.primary);
    let danger = runtime_design::rgb(t.danger);
    let (mut bg, mut fg, mut line) = if destructive {
        (runtime_design::rgb(t.surface), danger, danger)
    } else if primary {
        (accent, runtime_design::rgb(t.button_ink), accent)
    } else {
        (
            runtime_design::rgb(t.surface),
            ink,
            runtime_design::rgb(t.border),
        )
    };
    match status {
        iced_button::Status::Disabled => {
            bg = color(&u.disabled_surface);
            fg = color(&u.disabled_text);
            line = color(&u.divider);
        }
        iced_button::Status::Hovered | iced_button::Status::Pressed => {
            if destructive {
                bg = color(&u.danger_hover);
                fg = Color::WHITE;
                line = bg;
            } else if primary {
                bg = color(if matches!(status, iced_button::Status::Pressed) {
                    &u.primary_pressed
                } else {
                    &u.primary_hover
                });
                line = bg;
            } else {
                bg = color(&u.secondary_hover);
                line = accent;
            }
        }
        _ => {}
    }
    iced_button::Style {
        snap: true,
        background: Some(bg.into()),
        text_color: fg,
        border: stroke(line, t.border_width as f32, t.button_radius),
        shadow: Shadow::default(),
    }
}

pub fn input(status: text_input::Status) -> text_input::Style {
    let t = tokens();
    let u = ui();
    let ink = runtime_design::rgb(t.ink);
    let focus = color(&u.focus);
    let (bg, line, width, value) = match status {
        text_input::Status::Focused { .. } => (runtime_design::rgb(t.input), focus, 3.0, ink),
        text_input::Status::Hovered => (runtime_design::rgb(t.input), focus, 1.0, ink),
        text_input::Status::Disabled => (
            color(&u.disabled_surface),
            runtime_design::rgb(t.border),
            1.0,
            color(&u.disabled_text),
        ),
        _ => (
            runtime_design::rgb(t.input),
            runtime_design::rgb(t.border),
            1.0,
            ink,
        ),
    };
    text_input::Style {
        background: bg.into(),
        border: stroke(line, width, t.input_radius),
        icon: value,
        placeholder: color(&u.muted),
        value,
        selection: color(&u.selection),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn rgb(v: &str) -> u32 {
        u32::from_str_radix(&v[1..], 16).unwrap()
    }
    fn lum(v: u32) -> f64 {
        let c = |n: u32| {
            let x = n as f64 / 255.;
            if x <= 0.04045 {
                x / 12.92
            } else {
                ((x + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * c(v >> 16) + 0.7152 * c((v >> 8) & 255) + 0.0722 * c(v & 255)
    }
    fn contrast(a: u32, b: u32) -> f64 {
        let a = lum(a);
        let b = lum(b);
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }
    #[test]
    fn reader_modes_and_accents() {
        for mode in [Mode::Light, Mode::Dark, Mode::System] {
            for accent in [Accent::Jade, Accent::Indigo, Accent::Clay] {
                for system in [false, true] {
                    let a = Appearance {
                        mode,
                        accent,
                        ..Appearance::default()
                    };
                    let t = a.palette(system).validate().unwrap();
                    assert_eq!(
                        t.ink > t.background,
                        mode == Mode::Dark || (mode == Mode::System && system)
                    );
                    assert!(contrast(t.primary, t.surface) >= 4.5);
                    assert!(contrast(t.success, t.surface) >= 4.5);
                    assert!(contrast(t.border, t.input) >= 3.0);
                }
            }
        }
        assert!(serde_json::from_str::<Appearance>(r#"{"mode":"invalid"}"#).is_err());
    }
    #[test]
    fn professional_contrast_and_sizes() {
        let t = tokens();
        let u = ui();
        assert_eq!(u.schema_version, 1);
        for (a, b) in [
            (t.ink, t.surface),
            (t.ink, t.background),
            (t.ink, t.input),
            (t.button_ink, t.primary),
            (t.button_ink, rgb(&u.primary_hover)),
            (t.button_ink, rgb(&u.primary_pressed)),
            (rgb(&u.muted), t.surface),
            (rgb(&u.muted), t.background),
            (rgb(&u.muted), t.input),
            (t.ink, rgb(&u.secondary_hover)),
            (t.ink, rgb(&u.selection)),
            (t.success, rgb(&u.success_surface)),
            (t.danger, t.surface),
            (t.danger, rgb(&u.danger_surface)),
            (0xffffff, rgb(&u.danger_hover)),
            (rgb(&u.warning), rgb(&u.warning_surface)),
            (t.primary, rgb(&u.info_surface)),
            (rgb(&u.disabled_text), rgb(&u.disabled_surface)),
        ] {
            assert!(
                contrast(a, b) >= 4.5,
                "{a:06X} / {b:06X}: {}",
                contrast(a, b)
            );
        }
        for (a, b) in [
            (t.border, t.input),
            (t.border, t.background),
            (rgb(&u.focus), t.input),
            (rgb(&u.focus), t.background),
            (t.primary, t.background),
        ] {
            assert!(contrast(a, b) >= 3.0);
        }
        assert!(u.button_height >= 44);
        assert!(u.body_size >= 16);
        assert!(u.small_size >= 14);
        assert!(u.min_window_width < u.window_width && u.min_window_height < u.window_height);
    }
}
