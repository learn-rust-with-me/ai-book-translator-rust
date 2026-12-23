//! Artwork exported from the approved design. Alpha masks stay independent
//! of the renderer and the verified Iced font. Never substitute them for a PDF.
use iced::{
    widget::image::{self, Handle},
    Color, ContentFit,
};
use std::sync::OnceLock;

#[derive(Clone, Copy)]
#[repr(usize)]
pub(crate) enum Icon {
    Home,
    Books,
    Cpu,
    Link,
    Paint,
    Help,
    Lock,
    Queue,
    Edit,
    Command,
    Search,
    Plus,
    Right,
    Left,
    Down,
    Close,
    Arrow,
    Play,
    Pause,
    Done,
    Check,
    Wait,
    Wave,
    More,
    Grid,
    Lines,
    Book,
    Pdf,
    Sort,
    Monitor,
    Moon,
    History,
    Upload,
}
const COUNT: usize = Icon::Upload as usize + 1;
const SIDE: usize = 48;
const AREA: usize = SIDE * SIDE;
const ALPHA: &[u8; AREA * COUNT] = include_bytes!("../../assets/symbols.a8");

// Keep stable handles across Iced view passes and periodic catalog refreshes.
pub(super) struct Icons {
    inks: [Color; 3],
    glyphs: [[OnceLock<Handle>; COUNT]; 3],
}
impl Default for Icons {
    fn default() -> Self {
        Self {
            inks: [Color::TRANSPARENT; 3],
            glyphs: std::array::from_fn(|_| std::array::from_fn(|_| OnceLock::new())),
        }
    }
}
impl Icons {
    pub fn recolor(&mut self, colors: [Color; 3]) {
        if self.inks != colors {
            *self = Self {
                inks: colors,
                ..Self::default()
            };
        }
    }
    pub fn get(&self, icon: Icon, ink: usize, size: f32) -> image::Image {
        let i = icon as usize;
        let handle = self.glyphs[ink][i].get_or_init(|| {
            let [r, g, b, _] = self.inks[ink].into_rgba8();
            let pixels: Vec<u8> = ALPHA[i * AREA..(i + 1) * AREA]
                .iter()
                .flat_map(|&a| [r, g, b, a])
                .collect();
            Handle::from_rgba(SIDE as u32, SIDE as u32, pixels)
        });
        image::Image::new(handle.clone()).width(size).height(size)
    }
}

pub(super) fn lake(dark: bool) -> image::Image {
    static LAKES: [OnceLock<Handle>; 2] = [const { OnceLock::new() }; 2];
    let bytes: &'static [u8] = if dark {
        include_bytes!("../../assets/lake-dark.png")
    } else {
        include_bytes!("../../assets/lake-light.png")
    };
    image::Image::new(
        LAKES[dark as usize]
            .get_or_init(|| Handle::from_bytes(bytes))
            .clone(),
    )
    .content_fit(ContentFit::Fill)
    .width(iced::Length::Fill)
    .height(iced::Length::Fill)
}
pub(super) fn mark(dark: bool) -> image::Image {
    static MARKS: [OnceLock<Handle>; 2] = [const { OnceLock::new() }; 2];
    let bytes: &'static [u8] = if dark {
        include_bytes!("../../assets/mark-dark.png")
    } else {
        include_bytes!("../../assets/mark-light.png")
    };
    image::Image::new(
        MARKS[dark as usize]
            .get_or_init(|| Handle::from_bytes(bytes))
            .clone(),
    )
    .width(34)
    .height(34)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn symbols_have_ink_and_transparency() {
        for glyph in ALPHA.as_chunks::<AREA>().0 {
            assert!(glyph.contains(&0) && glyph.contains(&255));
        }
    }
}
