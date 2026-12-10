use iced::{
    widget::{button, container, text_input},
    Border, Color, Font, Shadow, Theme,
};
pub const BLACK: Color = Color::BLACK;
pub const WHITE: Color = Color::WHITE;
pub const RED: Color = Color::from_rgb(1.0, 0.0, 0.0);
pub const GRAY: Color = Color::from_rgb(0.8, 0.8, 0.8);
pub const SUNKEN: Color = Color::from_rgb(0.94, 0.94, 0.94);
pub const HEAD: Font = Font::with_name("Archivo Black");
pub const BODY: Font = Font::with_name("Work Sans");
pub const MONO: Font = Font::with_name("Space Mono");
pub fn border(color: Color, width: f32) -> Border {
    Border {
        color,
        width,
        radius: 0.0.into(),
    }
}
pub fn panel(_: &Theme) -> container::Style {
    container::Style {
        snap: true,
        text_color: Some(BLACK),
        background: Some(WHITE.into()),
        border: border(BLACK, 3.0),
        shadow: Shadow::default(),
    }
}
pub fn heavy(t: &Theme) -> container::Style {
    container::Style {
        border: border(BLACK, 5.0),
        ..panel(t)
    }
}
pub fn inverse(_: &Theme) -> container::Style {
    container::Style {
        snap: true,
        text_color: Some(WHITE),
        background: Some(BLACK.into()),
        border: border(BLACK, 3.0),
        shadow: Shadow::default(),
    }
}
pub fn button_style(primary: bool, destructive: bool, status: button::Status) -> button::Style {
    let (bg, fg, stroke, width) = match status {
        button::Status::Disabled => (SUNKEN, Color::from_rgb(0.35, 0.35, 0.35), GRAY, 3.0),
        button::Status::Hovered if destructive => (BLACK, RED, BLACK, 3.0),
        button::Status::Hovered if primary => (WHITE, BLACK, BLACK, 3.0),
        button::Status::Hovered => (BLACK, WHITE, BLACK, 3.0),
        button::Status::Pressed => (BLACK, WHITE, BLACK, 5.0),
        _ if destructive => (RED, WHITE, BLACK, 3.0),
        _ if primary => (BLACK, WHITE, BLACK, 3.0),
        _ => (WHITE, BLACK, BLACK, 3.0),
    };
    button::Style {
        snap: true,
        background: Some(bg.into()),
        text_color: fg,
        border: border(stroke, width),
        shadow: Shadow::default(),
    }
}
pub fn input(_: &Theme, status: text_input::Status) -> text_input::Style {
    let (bg, b) = match status {
        text_input::Status::Focused { .. } => (SUNKEN, border(BLACK, 5.0)),
        text_input::Status::Hovered => (Color::from_rgb(0.91, 0.91, 0.91), border(BLACK, 3.0)),
        text_input::Status::Disabled => (Color::from_rgb(0.96, 0.96, 0.96), border(GRAY, 3.0)),
        _ => (SUNKEN, border(BLACK, 3.0)),
    };
    text_input::Style {
        background: bg.into(),
        border: b,
        icon: BLACK,
        placeholder: Color::from_rgb(0.35, 0.35, 0.35),
        value: BLACK,
        selection: GRAY,
    }
}
