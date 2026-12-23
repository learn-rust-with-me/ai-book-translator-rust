//! Presentation only: no access to jobs, credentials or MCP processes.
use crate::professional as pro;
use crate::rawblock as rb;
use crate::runtime_design::{rgb as runtime_rgb, Tokens};
use iced::{
    theme::Palette,
    widget::{button, container, text_input},
    Border, Color, Font, Shadow, Theme, Vector,
};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Design {
    #[default]
    Professional,
    RawBlock,
    ShopVibe,
    Flip7,
    VerdanaHealth,
    Custom(Tokens),
}
impl std::fmt::Display for Design {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Professional => "Translator Professional",
            Self::RawBlock => "RawBlock",
            Self::ShopVibe => "ShopVibe",
            Self::Flip7 => "Flip7",
            Self::VerdanaHealth => "Verdana Health",
            Self::Custom(ref t) => t.label(),
        })
    }
}
fn rgb(v: u32) -> Color {
    Color::from_rgb8((v >> 16) as u8, (v >> 8) as u8, v as u8)
}
fn border(c: Color, w: f32, r: f32) -> Border {
    Border {
        color: c,
        width: w,
        radius: r.into(),
    }
}
impl Design {
    pub const ALL: [Self; 5] = [
        Self::Professional,
        Self::RawBlock,
        Self::ShopVibe,
        Self::Flip7,
        Self::VerdanaHealth,
    ];
    pub fn load(root: &Path) -> Result<Self, String> {
        match std::fs::read(root.join("appearance.json")) {
            Ok(b) => {
                let d: Self = serde_json::from_slice(&b).map_err(|e| e.to_string())?;
                if let Self::Custom(t) = d {
                    t.validate()?;
                }
                Ok(d)
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e.to_string()),
        }
    }
    pub fn save(self, root: &Path) -> Result<(), String> {
        let b = serde_json::to_vec_pretty(&self).map_err(|e| e.to_string())?;
        {
            let tmp = root.join("appearance.json.tmp");
            std::fs::write(&tmp, b).map_err(|e| e.to_string())?;
            std::fs::rename(&tmp, root.join("appearance.json")).map_err(|e| e.to_string())
        }
    }
    pub fn background(self) -> Color {
        rgb(match self {
            Self::Professional => pro::tokens().background,
            Self::RawBlock => 0xffffff,
            Self::ShopVibe => 0xfafafa,
            Self::Flip7 => 0xeff8f7,
            Self::VerdanaHealth => 0xf8fafc,
            Self::Custom(t) => t.background,
        })
    }
    pub fn ink(self) -> Color {
        rgb(match self {
            Self::Professional => pro::tokens().ink,
            Self::RawBlock => 0,
            Self::ShopVibe => 0x171717,
            Self::Flip7 => 0x174c49,
            Self::VerdanaHealth => 0x0f172a,
            Self::Custom(t) => t.ink,
        })
    }
    pub fn primary(self) -> Color {
        rgb(match self {
            Self::Professional => pro::tokens().primary,
            Self::RawBlock => 0,
            Self::ShopVibe => 0xd946ef,
            Self::Flip7 => 0x2ba8a2,
            Self::VerdanaHealth => 0x0f172a,
            Self::Custom(t) => t.primary,
        })
    }
    pub fn success(self) -> Color {
        rgb(match self {
            Self::Professional => pro::tokens().success,
            Self::RawBlock => 0x008000,
            Self::ShopVibe => 0x166534,
            Self::Flip7 => 0x176b3b,
            Self::VerdanaHealth => 0x167344,
            Self::Custom(t) => t.success,
        })
    }
    fn danger(self) -> Color {
        rgb(match self {
            Self::Professional => pro::tokens().danger,
            Self::RawBlock => 0xff0000,
            Self::ShopVibe | Self::VerdanaHealth => 0xef4444,
            Self::Flip7 => 0xe74c3c,
            Self::Custom(t) => t.danger,
        })
    }
    fn line(self) -> Color {
        rgb(match self {
            Self::Professional => pro::tokens().border,
            Self::RawBlock => 0,
            Self::ShopVibe => 0xe5e5e5,
            Self::Flip7 => 0x3cc4bd,
            Self::VerdanaHealth => 0xe2e8f0,
            Self::Custom(t) => t.border,
        })
    }
    /// Recognize a resolved built-in palette without treating a user theme
    /// with a similar name as a preset.
    pub fn is_professional(self) -> bool {
        match self {
            Self::Professional => true,
            Self::Custom(t) => [pro::Accent::Jade, pro::Accent::Indigo, pro::Accent::Clay]
                .into_iter()
                .any(|accent| {
                    let appearance = pro::Appearance {
                        accent,
                        ..Default::default()
                    };
                    t == appearance.palette(false) || t == appearance.palette(true)
                }),
            _ => false,
        }
    }
    pub fn head(self) -> Font {
        match self {
            Self::Professional => pro::heading_font(),
            Self::RawBlock => rb::HEAD,
            Self::ShopVibe => Font::with_name("Poppins"),
            Self::Flip7 => Font::DEFAULT,
            Self::VerdanaHealth => Font::with_name("Plus Jakarta Sans"),
            Self::Custom(_) if self.is_professional() => pro::heading_font(),
            Self::Custom(t) => t.headline_font.font(),
        }
    }
    pub fn body(self) -> Font {
        match self {
            Self::Professional => pro::tokens().body_font.font(),
            Self::RawBlock => rb::BODY,
            Self::ShopVibe => Font::with_name("Nunito"),
            Self::Flip7 => Font::DEFAULT,
            Self::VerdanaHealth => Font::with_name("DM Sans"),
            Self::Custom(t) => t.body_font.font(),
        }
    }
    pub fn mono(self) -> Font {
        match self {
            Self::Professional => pro::tokens().mono_font.font(),
            Self::RawBlock | Self::ShopVibe => rb::MONO,
            Self::Flip7 => Font::MONOSPACE,
            Self::VerdanaHealth => Font::with_name("Fira Code"),
            Self::Custom(t) => t.mono_font.font(),
        }
    }
    pub fn headline_size(self, size: u16) -> u16 {
        match self {
            Self::Professional => {
                if size >= 48 {
                    pro::tokens().heading_size
                } else if size >= 32 {
                    pro::ui().section_size
                } else {
                    size
                }
            }
            Self::RawBlock => size,
            Self::ShopVibe => {
                if size >= 48 {
                    40
                } else if size >= 32 {
                    26
                } else {
                    size
                }
            }
            Self::Flip7 => {
                if size >= 48 {
                    36
                } else if size >= 32 {
                    24
                } else {
                    size
                }
            }
            Self::VerdanaHealth => {
                if size >= 48 {
                    32
                } else if size >= 32 {
                    24
                } else {
                    size
                }
            }
            Self::Custom(t) => {
                if size >= 48 {
                    t.heading_size
                } else if size >= 32 {
                    (t.heading_size * 2 / 3).max(20)
                } else {
                    size
                }
            }
        }
    }
    pub fn gap(self) -> u16 {
        match self {
            Self::Professional => pro::tokens().gap,
            Self::RawBlock => 16,
            Self::ShopVibe => 24,
            Self::Flip7 => 16,
            Self::VerdanaHealth => 24,
            Self::Custom(t) => t.gap,
        }
    }
    pub fn theme(self) -> Theme {
        Theme::custom(
            self.to_string(),
            Palette {
                background: self.background(),
                text: self.ink(),
                primary: self.primary(),
                success: self.success(),
                warning: pro::color(&pro::ui().warning),
                danger: self.danger(),
            },
        )
    }
    fn shadow(self, heavy: bool) -> Shadow {
        if self == Self::Professional {
            return Shadow::default();
        }
        if matches!(self,Self::Custom(t) if !t.shadow)
            || self == Self::RawBlock
            || self == Self::VerdanaHealth && !heavy
        {
            return Shadow::default();
        }
        let mut color = if self == Self::Flip7 {
            self.primary()
        } else {
            self.ink()
        };
        color.a = if heavy { 0.12 } else { 0.06 };
        Shadow {
            color,
            offset: Vector::new(0.0, if heavy { 4.0 } else { 2.0 }),
            blur_radius: if heavy { 16.0 } else { 6.0 },
        }
    }
    pub fn panel(self, heavy: bool) -> container::Style {
        if self == Self::Professional {
            return pro::panel(heavy);
        }
        if let Self::Custom(t) = self {
            return container::Style {
                snap: true,
                text_color: Some(self.ink()),
                background: Some(runtime_rgb(t.surface).into()),
                border: border(self.line(), t.border_width as f32, t.card_radius as f32),
                shadow: self.shadow(heavy),
            };
        }
        if self == Self::RawBlock {
            return if heavy {
                rb::heavy(&Theme::Light)
            } else {
                rb::panel(&Theme::Light)
            };
        }
        let radius = match self {
            Self::ShopVibe => 16.0,
            Self::Flip7 => 12.0,
            _ => 8.0,
        };
        container::Style {
            snap: true,
            text_color: Some(self.ink()),
            background: Some(Color::WHITE.into()),
            border: border(
                if heavy && self == Self::Flip7 {
                    rgb(0xffd23f)
                } else {
                    self.line()
                },
                1.0,
                radius,
            ),
            shadow: self.shadow(heavy),
        }
    }
    pub fn inverse(self) -> container::Style {
        if self == Self::Professional {
            let t = pro::tokens();
            return container::Style {
                snap: true,
                text_color: Some(runtime_rgb(t.button_ink)),
                background: Some(self.primary().into()),
                border: border(self.primary(), 0.0, t.card_radius as f32),
                shadow: Shadow::default(),
            };
        }
        if let Self::Custom(t) = self {
            return container::Style {
                snap: true,
                text_color: Some(runtime_rgb(t.button_ink)),
                background: Some(self.primary().into()),
                border: border(self.line(), 0.0, t.card_radius as f32),
                shadow: Shadow::default(),
            };
        }
        if self == Self::RawBlock {
            return rb::inverse(&Theme::Light);
        }
        let bg = match self {
            Self::ShopVibe => rgb(0x171717),
            Self::Flip7 => rgb(0x1e8c86),
            _ => self.primary(),
        };
        container::Style {
            snap: true,
            text_color: Some(Color::WHITE),
            background: Some(bg.into()),
            border: border(bg, 0.0, 8.0),
            shadow: Shadow::default(),
        }
    }
    pub fn button(self, primary: bool, destructive: bool, status: button::Status) -> button::Style {
        if self == Self::Professional {
            return pro::button(primary, destructive, status);
        }
        if let Self::Custom(t) = self {
            let (mut bg, mut fg) = if destructive {
                (
                    self.danger(),
                    if crate::runtime_design::readable_white(t.danger) {
                        Color::WHITE
                    } else {
                        Color::BLACK
                    },
                )
            } else if primary {
                (self.primary(), runtime_rgb(t.button_ink))
            } else {
                (runtime_rgb(t.surface), self.ink())
            };
            match status {
                button::Status::Disabled => {
                    bg = runtime_rgb(t.input);
                    fg = self.ink().scale_alpha(0.64);
                }
                button::Status::Hovered | button::Status::Pressed => {
                    std::mem::swap(&mut bg, &mut fg);
                }
                _ => {}
            }
            return button::Style {
                snap: true,
                background: Some(bg.into()),
                text_color: fg,
                border: border(self.line(), t.border_width as f32, t.button_radius as f32),
                shadow: self.shadow(false),
            };
        }
        if self == Self::RawBlock {
            return rb::button_style(primary, destructive, status);
        }
        let radius = if self == Self::VerdanaHealth {
            8.0
        } else {
            999.0
        };
        let p = if self == Self::Flip7 {
            rgb(0xffd23f)
        } else {
            self.primary()
        };
        let (mut bg, mut fg, mut line, mut width) = if destructive {
            (self.danger(), Color::WHITE, self.danger(), 0.0)
        } else if primary {
            (
                p,
                if self == Self::Flip7 {
                    self.ink()
                } else {
                    Color::WHITE
                },
                p,
                0.0,
            )
        } else {
            (Color::WHITE, self.ink(), self.primary(), 1.0)
        };
        match status {
            button::Status::Disabled => {
                bg = rgb(0xf1f5f9);
                fg = rgb(0x64748b);
                line = self.line();
                width = 1.0;
            }
            button::Status::Hovered | button::Status::Pressed => {
                if destructive {
                    bg = rgb(0xdc2626)
                } else if primary {
                    bg = match self {
                        Self::ShopVibe => rgb(0xc026d3),
                        Self::Flip7 => rgb(0xe6b800),
                        _ => rgb(0x020617),
                    }
                } else {
                    bg = match self {
                        Self::ShopVibe => rgb(0xfdf4ff),
                        Self::Flip7 => rgb(0xe8f6f5),
                        _ => rgb(0xf1f5f9),
                    }
                }
            }
            _ => {}
        }
        button::Style {
            snap: true,
            background: Some(bg.into()),
            text_color: fg,
            border: border(line, width, radius),
            shadow: if primary && !matches!(status, button::Status::Disabled) {
                self.shadow(false)
            } else {
                Shadow::default()
            },
        }
    }
    pub fn input(self, status: text_input::Status) -> text_input::Style {
        if self == Self::Professional {
            return pro::input(status);
        }
        if let Self::Custom(t) = self {
            return text_input::Style {
                background: runtime_rgb(t.input).into(),
                border: border(
                    if matches!(status, text_input::Status::Focused { .. }) {
                        self.primary()
                    } else {
                        self.line()
                    },
                    if matches!(status, text_input::Status::Focused { .. }) {
                        (t.border_width + 1) as f32
                    } else {
                        t.border_width as f32
                    },
                    t.input_radius as f32,
                ),
                icon: self.ink(),
                placeholder: self.ink(),
                value: self.ink(),
                selection: self.primary().scale_alpha(0.30),
            };
        }
        if self == Self::RawBlock {
            return rb::input(&Theme::Light, status);
        }
        let radius = if self == Self::ShopVibe { 12.0 } else { 8.0 };
        let mut bg = if self == Self::Flip7 {
            rgb(0xfff8e7)
        } else {
            Color::WHITE
        };
        let (stroke, width) = match status {
            text_input::Status::Focused { .. } => (self.primary(), 2.0),
            text_input::Status::Hovered => (self.primary(), 1.0),
            text_input::Status::Disabled => {
                bg = rgb(0xf1f5f9);
                (self.line(), 1.0)
            }
            _ => (self.line(), 1.0),
        };
        text_input::Style {
            background: bg.into(),
            border: border(stroke, width, radius),
            icon: self.ink(),
            placeholder: rgb(0x64748b),
            value: self.ink(),
            selection: rgb(0xcbd5e1),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_roundtrip() {
        for d in Design::ALL {
            assert_eq!(
                serde_json::from_str::<Design>(&serde_json::to_string(&d).unwrap()).unwrap(),
                d
            );
        }
    }
    #[test]
    fn distinct_palettes() {
        for (i, a) in Design::ALL.iter().enumerate() {
            for b in &Design::ALL[i + 1..] {
                assert_ne!(a.primary(), b.primary());
            }
        }
    }
}
