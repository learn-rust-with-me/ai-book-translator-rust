use super::*;
use crate::catalog::Sort;
use iced::widget::column;
use iced::widget::{mouse_area, opaque, operation, stack, tooltip};
use iced::{Alignment, Task};
use pro::Appearance;

#[derive(Debug, Clone)]
pub(crate) enum Event {
    Width(f32),
    System(iced::theme::Mode),
    Appearance(Appearance),
    Commands,
    Close,
    Dismiss,
    Sort(Sort),
    Batch,
    Details(String),
    Checkpoint(String),
    Advanced,
    Job(i64),
}

#[derive(Debug)]
enum Dialog {
    Commands,
    Details(String),
}

pub(crate) struct State {
    pub prefs: Appearance,
    pub width: f32,
    pub(super) icons: art::Icons,
    pub picking: bool,
    pub advanced: bool,
    pub job: Option<i64>,
    system_dark: bool,
    dialog: Option<Dialog>,
}
impl State {
    pub fn load(root: &std::path::Path) -> Self {
        let prefs = security_core::bounded_read(&root.join("reader-settings.json"), 4096)
            .ok()
            .and_then(|buf| serde_json::from_slice(&buf).ok())
            .unwrap_or_default();
        Self {
            prefs,
            system_dark: false,
            width: pro::ui().window_width as f32,
            icons: Default::default(),
            dialog: None,
            picking: false,
            advanced: false,
            job: None,
        }
    }
    pub fn clear_library(&mut self) {
        self.picking = false;
        self.job = None;
        self.close_details();
    }
    pub fn close_details(&mut self) -> bool {
        if matches!(self.dialog, Some(Dialog::Details(_))) {
            self.close();
            return true;
        }
        false
    }
    pub fn close(&mut self) {
        self.dialog = None;
    }
    pub fn palette(&self) -> iced_design_framework::Tokens {
        self.prefs.palette(self.system_dark)
    }
    pub fn compact(&self) -> bool {
        self.prefs.compact || self.width < 1000.0
    }
    pub fn rail_width(&self) -> f32 {
        if self.compact() {
            72.0
        } else {
            pro::ui().sidebar_width as f32
        }
    }
    pub fn content_width(&self) -> f32 {
        (self.width - self.rail_width() - 2.0 * f32::from(pro::ui().page_padding) - 14.0).max(500.)
    }
}

impl App {
    pub fn visual(&self) -> Design {
        match self.design {
            Design::Professional if self.reader.palette() != pro::tokens() => {
                Design::Custom(self.reader.palette())
            }
            other => other,
        }
    }
    pub fn refresh_icons(&mut self) {
        let d = self.visual();
        let contrast = match d {
            Design::Custom(t) => iced_design_framework::runtime_design::rgb(t.button_ink),
            _ => Color::WHITE,
        };
        self.reader
            .icons
            .recolor([subtle(d), d.primary(), contrast]);
    }
}

pub(crate) fn interact(a: &mut App, event: Event) -> Task<Message> {
    match event {
        Event::Width(width) => a.reader.width = width,
        Event::System(mode) => a.reader.system_dark = mode == iced::theme::Mode::Dark,
        Event::Appearance(prefs) => {
            let save = || -> std::io::Result<()> {
                let file = tempfile::NamedTempFile::new_in(&a.root)?;
                serde_json::to_writer(&file, &prefs)?;
                file.persist(a.root.join("reader-settings.json"))?;
                Ok(())
            };
            if let Err(err) = save() {
                a.notice = format!("Không lưu được tùy chọn hiển thị. {err}");
                a.error = true;
            }
            a.reader.prefs = prefs;
        }
        Event::Dismiss => {
            a.notice.clear();
            a.error = false;
        }
        Event::Commands => {
            a.reader.dialog = Some(Dialog::Commands);
            return operation::focus(COMMAND_ID);
        }
        Event::Close => {
            a.reader.close();
            a.command.clear();
        }
        Event::Sort(sort) => {
            a.catalog.sort = sort;
            a.catalog.page = 0;
            return crate::cover_job(a);
        }
        Event::Batch => {
            a.reader.picking = !a.reader.picking && a.catalog.selected.is_empty();
            if !a.reader.picking {
                a.catalog.selected.clear()
            }
        }
        Event::Advanced => a.reader.advanced = !a.reader.advanced,
        Event::Job(id) => a.reader.job = (a.reader.job != Some(id)).then_some(id),
        Event::Details(key) => {
            if a.catalog.items.iter().any(|e| e.key == key) {
                a.reader.dialog = Some(Dialog::Details(key));
                // Clear focus from the library search while the dialog is open.
                return operation::focus("no-text-input");
            }
        }
        Event::Checkpoint(key) => {
            if Available::new(a).edit_book && a.books.contains(&key) {
                a.reader.close();
                a.page = Page::Dashboard;
                return Task::batch([to_top(), crate::update(a, Message::SelectBook(key))]);
            }
        }
    }
    Task::none()
}

pub(crate) fn to_top() -> Task<Message> {
    operation::snap_to(SCROLL_ID, operation::RelativeOffset::START)
}
pub(super) fn mix(a: Color, b: Color, t: f32) -> Color {
    Color::from_rgb(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
    )
}
pub(super) fn dark(d: Design) -> bool {
    d.background().g < d.ink().g && d.background().r < d.ink().r
}
pub(super) fn subtle(d: Design) -> Color {
    if d == Design::Professional {
        pro::color(&pro::ui().muted)
    } else {
        mix(d.ink(), d.background(), 0.23)
    }
}
pub(super) fn fill(c: Color, r: f32) -> container::Style {
    container::Style {
        background: Some(c.into()),
        border: iced::border::rounded(r),
        ..Default::default()
    }
}
pub(super) fn tint(d: Design) -> Color {
    mix(
        d.background(),
        d.primary(),
        if dark(d) { 0.17 } else { 0.11 },
    )
}
pub(super) fn flat(d: Design, active: bool, state: button::Status) -> button::Style {
    let hot = matches!(state, button::Status::Hovered | button::Status::Pressed);
    button::Style {
        text_color: if active { d.primary() } else { subtle(d) },
        background: if active {
            Some(tint(d).into())
        } else if hot {
            Some(d.ink().scale_alpha(0.065).into())
        } else {
            None
        },
        border: iced::border::rounded(8),
        ..Default::default()
    }
}
pub(super) fn symbol(a: &App, i: Icon, active: bool) -> image::Image {
    a.reader.icons.get(i, usize::from(active), 19.)
}
pub(crate) fn tool<'a>(
    a: &App,
    i: Icon,
    label: &str,
    message: Message,
    active: bool,
) -> Element<'a, Message> {
    let d = a.visual();
    tooltip(
        button(symbol(a, i, active))
            .padding(9)
            .style(move |_, s| flat(d, active, s))
            .on_press(message),
        container(body(d, label).size(13))
            .padding(8)
            .style(move |_| d.panel(false)),
        tooltip::Position::Top,
    )
    .into()
}
pub(crate) fn with_icon<'a>(
    a: &App,
    i: Icon,
    label: &str,
    message: Option<Message>,
    primary: bool,
) -> Element<'a, Message> {
    let d = a.visual();
    let glyph = a
        .reader
        .icons
        .get(i, if primary && message.is_some() { 2 } else { 0 }, 17.);
    button(
        row![glyph, body(d, label).size(14).font(d.head())]
            .spacing(7)
            .align_y(Alignment::Center),
    )
    .height(44)
    .padding([11, 14])
    .style(move |_, s| d.button(primary, false, s))
    .on_press_maybe(message)
    .into()
}

fn rail<'a>(a: &App) -> Element<'a, Message> {
    let d = a.visual();
    let compact = a.reader.compact();
    let nav = |idx: usize, glyph: Icon| -> Element<'a, Message> {
        let (p, label) = PAGES[idx];
        let active = a.page == p;
        let mut inner = row![symbol(a, glyph, active)]
            .spacing(12)
            .align_y(Alignment::Center);
        if !compact {
            inner = inner.push(
                body(d, label)
                    .font(if active { d.head() } else { d.body() })
                    .size(15)
                    .width(Length::Fill),
            );
            if p == Page::Jobs {
                let count = a.jobs.iter().filter(|j| queue::current(j)).count();
                if count > 0 {
                    inner = inner.push(
                        container(body(d, count.to_string()).size(13).color(d.primary()))
                            .padding([2, 6])
                            .style(move |_| fill(tint(d), 6.)),
                    )
                }
            }
        }
        let target = button(
            container(inner)
                .align_y(iced::alignment::Vertical::Center)
                .height(Length::Fill),
        )
        .width(Length::Fill)
        .height(44)
        .padding([0, 13])
        .style(move |_, s| flat(d, active, s))
        .on_press(Message::Navigate(p));
        tooltip(
            target,
            container(body(d, format!("{label}   Alt+{}", idx + 1)).size(13))
                .style(move |_| d.panel(false))
                .padding(8),
            tooltip::Position::Right,
        )
        .delay(std::time::Duration::from_millis(400))
        .into()
    };
    let mut brand = row![art::mark(dark(d))]
        .spacing(8)
        .align_y(Alignment::Center);
    if !compact {
        brand = brand.push(heading(d, "Book Translator").size(18));
    }
    let group = |label: &str| container(muted(d, label).font(d.head()).size(12)).padding([5, 12]);
    let mut top = column![container(brand).padding([16, 6])].spacing(4);
    if !compact {
        top = top.push(group("KHÔNG GIAN"));
    }
    top = top
        .push(nav(0, Icon::Home))
        .push(nav(1, Icon::Books))
        .push(nav(7, Icon::Queue))
        .push(nav(8, Icon::Edit))
        .push(Space::new().height(12));
    if !compact {
        top = top.push(group("THIẾT LẬP"));
    }
    top = top
        .push(nav(2, Icon::Cpu))
        .push(nav(3, Icon::Link))
        .push(nav(6, Icon::Lock))
        .push(nav(4, Icon::Paint));
    let command = if compact {
        tool(
            a,
            Icon::Command,
            "Lệnh nhanh · Ctrl+K",
            Message::FocusCommand,
            false,
        )
    } else {
        button(
            row![
                symbol(a, Icon::Command, false),
                body(d, "Lệnh").size(15).width(Length::Fill),
                muted(d, "Ctrl K").size(12)
            ]
            .spacing(12)
            .align_y(Alignment::Center),
        )
        .padding([11, 13])
        .height(44)
        .width(Length::Fill)
        .style(move |_, s| flat(d, false, s))
        .on_press(Message::FocusCommand)
        .into()
    };
    let mut foot = column![command, nav(5, Icon::Help)].spacing(4);
    if !compact {
        let (name, model) = match a.engine.engine {
            Engine::Workspace => ("ChatGPT", "Workspace · MCP"),
            Engine::Ollama => ("Ollama", a.engine.model.as_str()),
            _ => (a.engine.engine.cli(), a.engine.model.as_str()),
        };
        foot = foot.push(iced::widget::rule::horizontal(1)).push(
            button(
                row![
                    symbol(a, Icon::Cpu, true),
                    column![
                        body(d, name).font(d.head()).size(14),
                        muted(d, short(model, 18)).size(12)
                    ]
                    .width(Length::Fill)
                    .spacing(3),
                    symbol(a, Icon::Right, false)
                ]
                .align_y(Alignment::Center)
                .spacing(10),
            )
            .padding([10, 8])
            .style(move |_, s| flat(d, false, s))
            .on_press(Message::Navigate(Page::Engine)),
        );
    }
    let bg = if dark(d) {
        mix(d.background(), d.ink(), 0.025)
    } else {
        mix(d.background(), d.primary(), 0.018)
    };
    container(column![scrollable(top).height(Length::Fill), foot].spacing(8))
        .width(a.reader.rail_width())
        .padding([10, 13])
        .height(Length::Fill)
        .style(move |_| fill(bg, 0.))
        .into()
}

fn modal<'a>(a: &'a App, av: &Available, dialog: &Dialog) -> Element<'a, Message> {
    let d = a.visual();
    let mut contents = column![row![
        heading(
            d,
            match dialog {
                Dialog::Commands => "Lệnh nhanh",
                Dialog::Details(_) => "Thông tin sách",
            }
        )
        .width(Length::Fill),
        tool(
            a,
            Icon::Close,
            "Đóng · Esc",
            Message::Interface(Event::Close),
            false
        )
    ]
    .align_y(Alignment::Center)]
    .spacing(12);
    match dialog {
        Dialog::Details(key) => {
            if let Some(entry) = a.catalog.items.iter().find(|e| e.key == *key) {
                contents = contents.push(library::details(a, entry, av));
            } else {
                contents = contents.push(muted(d, "Sách không còn trong thư viện."));
            }
        }
        Dialog::Commands => {
            contents = contents.push(
                row![
                    text_input("Tìm màn hình hoặc nhập lệnh", &a.command)
                        .id(COMMAND_ID)
                        .font(d.body())
                        .padding(11)
                        .on_input(Message::CommandInput)
                        .on_submit(Message::RunCommand)
                        .style(move |_, s| d.input(s)),
                    action(
                        d,
                        "Chạy",
                        (!a.command.trim().is_empty()).then_some(Message::RunCommand),
                        true,
                        false
                    )
                ]
                .spacing(8),
            );
            if a.error {
                contents = contents.push(status(d, &a.notice, Tone::Error));
            }
            for (i, (page, label)) in PAGES
                .iter()
                .enumerate()
                .filter(|(_, (_, l))| l.to_lowercase().contains(&a.command.trim().to_lowercase()))
            {
                contents = contents.push(
                    button(row![
                        body(d, *label).size(15).width(Length::Fill),
                        muted(d, format!("Alt + {}", i + 1))
                    ])
                    .width(Length::Fill)
                    .padding([8, 12])
                    .style(move |_, s| flat(d, false, s))
                    .on_press(Message::Navigate(*page)),
                );
            }
            contents = contents.push(muted(d, "Esc để đóng · Không nhập khóa API hoặc mật khẩu."));
        }
    }
    let dialog = container(scrollable(contents.padding([0, 6])))
        .max_width(580)
        .padding(20)
        .style(move |_| d.panel(false));
    let backdrop = mouse_area(
        container(Space::new())
            .width(Length::Fill)
            .height(Length::Fill)
            .style(|_| fill(Color::BLACK.scale_alpha(0.38), 0.)),
    )
    .on_press(Message::Interface(Event::Close));
    stack![
        opaque(backdrop),
        container(opaque(dialog)).padding(32).center(Length::Fill)
    ]
    .into()
}

pub(crate) fn view(a: &App) -> Element<'_, Message> {
    let d = a.visual();
    let av = Available::new(a);
    let page = match a.page {
        Page::Dashboard => dashboard(a, &av),
        Page::Setup => library::view(a, &av),
        Page::Engine => ai_engine(a, &av),
        Page::Connection => connection(a, &av),
        Page::Appearance => appearance(a),
        Page::Help => help(a),
        Page::Security => security(a),
        Page::Jobs => queue::view(a, &av),
        Page::Workspace => crate::workspace::view(a),
    };
    let mut content = column![].spacing(16);
    if !a.notice.is_empty() {
        let tone = if a.error {
            Tone::Error
        } else if a.busy {
            Tone::Warning
        } else {
            Tone::Neutral
        };
        content = content.push(
            row![
                container(status(d, &a.notice, tone)).width(Length::Fill),
                tool(
                    a,
                    Icon::Close,
                    "Ẩn thông báo",
                    Message::Interface(Event::Dismiss),
                    false
                )
            ]
            .align_y(Alignment::Center),
        );
    }
    let area = scrollable(
        content
            .push(page)
            .padding(pro::ui().page_padding)
            .width(Length::Fill),
    )
    .id(SCROLL_ID)
    .height(Length::Fill);
    let base = container(row![
        rail(a),
        iced::widget::rule::vertical(1),
        container(area).width(Length::Fill)
    ])
    .width(Length::Fill)
    .height(Length::Fill)
    .style(move |_| container::Style {
        text_color: Some(d.ink()),
        ..fill(d.background(), 0.)
    });
    if let Some(dialog) = &a.reader.dialog {
        stack![base, modal(a, &av, dialog)].into()
    } else {
        base.into()
    }
}

pub(super) fn short(s: &str, limit: usize) -> String {
    let clean = s.replace(['\r', '\n', '\t'], " ");
    if let Some((i, _)) = clean.char_indices().nth(limit) {
        format!("{}…", &clean[..i])
    } else {
        clean
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn batch_toggle_enters_selection_or_clears_existing_books() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = App::from_root(dir.path().into());
        let _ = interact(&mut app, Event::Batch);
        assert!(app.reader.picking);
        let _ = interact(&mut app, Event::Batch);
        assert!(!app.reader.picking);
        app.catalog.selected.insert("demo".into());
        let _ = interact(&mut app, Event::Batch);
        assert!(!app.reader.picking && app.catalog.selected.is_empty());
    }

    #[test]
    fn preferences_follow_system_and_collapse_at_small_widths() {
        let dir = tempfile::tempdir().unwrap();
        let prefs = Appearance {
            list: true,
            ..Appearance::default()
        };
        std::fs::write(
            dir.path().join("reader-settings.json"),
            serde_json::to_vec(&prefs).unwrap(),
        )
        .unwrap();
        let mut state = State::load(dir.path());
        assert_eq!(state.prefs, prefs);
        assert_eq!(state.palette(), pro::tokens());
        state.system_dark = true;
        assert_ne!(state.palette(), pro::tokens());
        state.width = 960.;
        assert!(state.compact());
        state.width = 1280.;
        assert!(!state.compact());
        state.dialog = Some(Dialog::Commands);
        assert!(!state.close_details());
        state.dialog = Some(Dialog::Details("demo".into()));
        assert!(state.close_details());
        assert!(state.dialog.is_none());
    }

    #[test]
    fn ignore_unknown_or_oversized_preferences() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("reader-settings.json");
        for invalid in [
            r#"{"list":true,"unexpected":1}"#.to_owned(),
            format!(r#"{{"list":true}}{}"#, " ".repeat(4096)),
        ] {
            std::fs::write(&file, invalid).unwrap();
            assert_eq!(State::load(dir.path()).prefs, Appearance::default());
        }
    }
}
