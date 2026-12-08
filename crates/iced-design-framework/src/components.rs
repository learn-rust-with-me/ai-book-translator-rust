//! Reusable widgets, independent of application messages and business logic.
use crate::Design;
use iced::{
    widget::{button, container, text, text_input},
    Element, Length,
};
pub fn body<'a>(d: Design, value: impl Into<String>) -> iced::widget::Text<'a> {
    text(value.into())
        .font(d.body())
        .shaping(iced::widget::text::Shaping::Advanced)
}
pub fn heading<'a>(d: Design, value: impl Into<String>, size: u16) -> iced::widget::Text<'a> {
    body(d, value)
        .font(d.head())
        .size(u32::from(d.headline_size(size)))
}
pub fn action<'a, M: Clone + 'a>(
    d: Design,
    label: &str,
    message: Option<M>,
    primary: bool,
    destructive: bool,
) -> Element<'a, M> {
    button(body(d, label).size(14))
        .padding([10, 16])
        .height(if d == Design::Professional {
            crate::professional::ui().button_height as f32
        } else {
            44.0
        })
        .style(move |_, s| d.button(primary, destructive, s))
        .on_press_maybe(message)
        .into()
}
pub fn panel<'a, M: 'a>(
    d: Design,
    content: impl Into<Element<'a, M>>,
    heavy: bool,
) -> Element<'a, M> {
    container(content)
        .padding(d.gap())
        .width(Length::Fill)
        .style(move |_| d.panel(heavy))
        .into()
}
pub fn input<'a, M: Clone + 'a>(
    d: Design,
    placeholder: &str,
    value: &str,
    on_input: impl Fn(String) -> M + 'a,
) -> Element<'a, M> {
    text_input(placeholder, value)
        .font(d.body())
        .padding(12)
        .style(move |_, s| d.input(s))
        .on_input(on_input)
        .into()
}
