//! Desktop presentation. No API calls or process launches in view functions.
mod art;
mod library;
mod queue;
mod shell;
pub(crate) use art::Icon;
pub(crate) use library::{cover, featured};
use shell::{dark, fill, flat, short, subtle, symbol, tint};
pub(crate) use shell::{interact, view, Event, State};
pub(crate) use shell::{to_top, tool, with_icon};

use super::{
    catalog::{Entry, Filter},
    resolve, App, Engine, Field, Message, Page, Provider,
};
use iced::{
    widget::{
        button, checkbox, column, container, image, pick_list, progress_bar, row, scrollable, text,
        text_input, Space,
    },
    Border, Color, ContentFit, Element, Length, Theme,
};
use iced_design_framework::{components, layout::Section, professional as pro, Design};
use std::time::Instant;
use task_scheduler::{Control, Job};

pub const SCROLL_ID: &str = "translator-content";
pub const COMMAND_ID: &str = "translator-command";

pub const PAGES: [(Page, &str); 9] = [
    (Page::Dashboard, "Tổng quan"),
    (Page::Setup, "Thư viện sách"),
    (Page::Engine, "Cấu hình AI"),
    (Page::Connection, "Kết nối MCP"),
    (Page::Appearance, "Giao diện"),
    (Page::Help, "Trợ giúp"),
    (Page::Security, "Bảo mật"),
    (Page::Jobs, "Hàng đợi"),
    (Page::Workspace, "Hiệu đính"),
];

/// Shared predicates for mouse actions and the keyboard command bar.
pub(crate) struct Available {
    registered: bool,
    pub idle: bool,
    pub register: bool,
    pub refresh: bool,
    pub build: bool,
    pub open_pdf: bool,
    pub start_worker: bool,
    pub start_tunnel: bool,
    pub change_provider: bool,
    pub edit_book: bool,
    pub batch_worker: bool,
}
impl Available {
    pub fn new(a: &App) -> Self {
        let idle = !a.busy && a.child.is_none() && a.worker.is_none();
        let edit_book = !a.busy && a.worker.is_none();
        let registered = a.engine.engine != Engine::Workspace
            && resolve(&a.root, &a.work).join("config.json").is_file();
        let model_ready = !a.engine.model.trim().is_empty();
        let consent_ready = if a.engine.engine.key().is_some() {
            a.cloud_consent
        } else if a.engine.engine == Engine::Ollama {
            security_core::ollama_url(&a.engine.local_url, a.remote_consent).is_ok()
        } else {
            true
        };
        let can_translate = idle
            && a.engine.engine != Engine::Workspace
            && model_ready
            && consent_ready
            && valid_limit(&a.engine.max_chunks)
            && valid_limit(&a.engine.max_requests);
        Self {
            registered,
            idle,
            edit_book,
            register: edit_book && !a.source.trim().is_empty(),
            refresh: !a.busy,
            build: !a.busy
                && a.worker.is_none()
                && a.progress
                    .as_ref()
                    .is_some_and(|p| p.total > 0 && p.remaining == 0 && !p.pdf_ready),
            open_pdf: a.progress.as_ref().is_some_and(|p| p.pdf_ready),
            start_worker: can_translate && registered,
            batch_worker: can_translate
                && !a.catalog.selected.is_empty()
                && a.catalog.ready_selection().next().is_some(),
            start_tunnel: a.child.is_some() && a.healthy && a.oauth && !a.tunnel.active(),
            change_provider: idle && !a.tunnel.active(),
        }
    }
}
fn valid_limit(s: &str) -> bool {
    s.trim().is_empty()
        || s.trim()
            .parse::<i64>()
            .is_ok_and(|n| (1..=10_000_000).contains(&n))
}

pub(super) fn reading_font() -> iced::Font {
    iced::Font::with_name(if cfg!(windows) {
        "Georgia"
    } else {
        "DejaVu Serif"
    })
}

pub(super) fn body<'a>(d: Design, value: impl Into<String>) -> iced::widget::Text<'a> {
    text(value.into())
        .font(d.body())
        .size(u32::from(pro::ui().body_size))
        .shaping(iced::widget::text::Shaping::Advanced)
}
pub(super) fn muted<'a>(d: Design, value: impl Into<String>) -> iced::widget::Text<'a> {
    body(d, value)
        .size(u32::from(pro::ui().small_size))
        .color(subtle(d))
}
pub(super) fn title<'a>(d: Design, value: impl Into<String>) -> iced::widget::Text<'a> {
    body(d, value)
        .font(d.head())
        .size(u32::from(d.headline_size(48)))
}
pub(super) fn heading<'a>(d: Design, value: impl Into<String>) -> iced::widget::Text<'a> {
    body(d, value)
        .font(d.head())
        .size(u32::from(d.headline_size(32)))
}
fn code<'a>(d: Design, value: impl Into<String>) -> iced::widget::Text<'a> {
    body(d, value).font(d.mono()).size(14)
}
pub(super) fn action<'a>(
    d: Design,
    label: &str,
    msg: Option<Message>,
    primary: bool,
    danger: bool,
) -> Element<'a, Message> {
    components::action(d, label, msg, primary, danger)
}
pub(super) fn panel<'a>(
    d: Design,
    content: impl Into<Element<'a, Message>>,
    emphasized: bool,
) -> Element<'a, Message> {
    container(content)
        .padding(if d.is_professional() {
            pro::ui().card_padding
        } else {
            d.gap()
        })
        .width(Length::Fill)
        .style(move |_| {
            let mut style = d.panel(emphasized);
            if d.is_professional() {
                style.border.color = mix_border(d);
            }
            style
        })
        .into()
}
fn mix_border(d: Design) -> Color {
    shell::mix(d.background(), d.ink(), 0.13)
}
fn status<'a>(d: Design, label: impl Into<String>, tone: Tone) -> Element<'a, Message> {
    let (fg, bg) = if d == Design::Professional {
        let u = pro::ui();
        match tone {
            Tone::Success => (d.success(), pro::color(&u.success_surface)),
            Tone::Warning => (pro::color(&u.warning), pro::color(&u.warning_surface)),
            Tone::Error => (
                iced_design_framework::runtime_design::rgb(pro::tokens().danger),
                pro::color(&u.danger_surface),
            ),
            Tone::Neutral => (d.ink(), pro::color(&u.info_surface)),
        }
    } else {
        let fg = match tone {
            Tone::Success => d.success(),
            Tone::Error if dark(d) => Color::from_rgb8(242, 162, 152),
            Tone::Warning if dark(d) => Color::from_rgb8(243, 182, 115),
            Tone::Error => Color::from_rgb8(163, 57, 48),
            Tone::Warning => pro::color(&pro::ui().warning),
            _ => d.ink(),
        };
        (fg, shell::mix(d.background(), fg, 0.09))
    };
    container(body(d, label).size(14).color(fg))
        .padding([5, 10])
        .style(move |_| container::Style {
            background: Some(bg.into()),
            border: Border {
                radius: if d == Design::RawBlock {
                    0.0.into()
                } else {
                    6.0.into()
                },
                ..Border::default()
            },
            ..Default::default()
        })
        .into()
}
#[derive(Clone, Copy)]
enum Tone {
    Neutral,
    Success,
    Warning,
    Error,
}

fn choice<'a, T: Clone + PartialEq + ToString + 'a>(
    d: Design,
    values: Vec<T>,
    selected: Option<T>,
    on_select: impl Fn(T) -> Message + 'a,
) -> Element<'a, Message> {
    pick_list(values, selected, on_select)
        .placeholder("Chọn một mục")
        .font(d.body())
        .text_size(u32::from(pro::ui().body_size))
        .padding([12, 12])
        .width(Length::Fill)
        .style(move |theme: &Theme, s| {
            if d != Design::Professional {
                return pick_list::default(theme, s);
            }
            let t = pro::tokens();
            let u = pro::ui();
            pick_list::Style {
                text_color: d.ink(),
                placeholder_color: pro::color(&u.muted),
                handle_color: d.ink(),
                background: Color::WHITE.into(),
                border: Border {
                    color: if s == pick_list::Status::Active {
                        iced_design_framework::runtime_design::rgb(t.border)
                    } else {
                        pro::color(&u.focus)
                    },
                    width: if matches!(s, pick_list::Status::Opened { .. }) {
                        2.0
                    } else {
                        1.0
                    },
                    radius: (t.input_radius as f32).into(),
                },
            }
        })
        .into()
}
fn labelled<'a>(
    d: Design,
    label: &str,
    help: &str,
    input: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    column![body(d, label), input.into(), muted(d, help)]
        .spacing(6)
        .width(Length::Fill)
        .into()
}
fn path_field<'a>(
    d: Design,
    label: &str,
    help: &str,
    value: &'a str,
    field: Field,
    enabled: bool,
    browse: bool,
) -> Element<'a, Message> {
    let mut input = text_input("Nhập giá trị…", value)
        .font(d.mono())
        .size(15)
        .padding(pro::ui().input_padding)
        .width(Length::Fill)
        .style(move |_, s| d.input(s));
    if enabled {
        input = input.on_input(move |v| Message::Change(field, v));
    }
    let mut line = row![input].spacing(8).align_y(iced::Alignment::Center);
    if browse {
        line = line.push(action(
            d,
            "Duyệt…",
            enabled.then_some(Message::Pick(field)),
            false,
            false,
        ));
    }
    labelled(d, label, help, line)
}
fn text_field<'a>(
    d: Design,
    label: &str,
    help: &str,
    value: &'a str,
    enabled: bool,
    on_input: impl Fn(String) -> Message + 'a,
) -> Element<'a, Message> {
    let mut input = text_input("Nhập giá trị…", value)
        .font(d.body())
        .size(u32::from(pro::ui().body_size))
        .padding(pro::ui().input_padding)
        .width(Length::Fill)
        .style(move |_, s| d.input(s));
    if enabled {
        input = input.on_input(on_input);
    }
    labelled(d, label, help, input)
}
fn book_key(a: &App) -> Option<String> {
    resolve(&a.root, &a.work)
        .file_name()
        .map(|v| v.to_string_lossy().into_owned())
        .filter(|v| a.books.contains(v))
}
fn book_select<'a>(a: &'a App, av: &Available) -> Element<'a, Message> {
    let d = a.visual();
    if !av.edit_book || a.books.is_empty() {
        return muted(
            d,
            if a.books.is_empty() {
                "Chưa phát hiện sách trong thư viện. Đăng ký PDF trong Thư viện sách.".to_owned()
            } else {
                format!(
                    "Sách đang chọn: {} (đang xử lý)",
                    book_key(a).unwrap_or_else(|| a.work.clone())
                )
            },
        )
        .into();
    }
    choice(d, a.books.clone(), book_key(a), Message::SelectBook)
}
fn metric<'a>(d: Design, label: &str, value: impl Into<String>) -> Element<'a, Message> {
    panel(
        d,
        column![
            muted(d, label),
            code(d, value).size(u32::from(pro::ui().metric_size))
        ]
        .spacing(6),
        false,
    )
}
fn progress<'a>(a: &'a App, av: &Available) -> Element<'a, Message> {
    let d = a.visual();
    if let Some(entry) = book_key(a).and_then(|key| a.catalog.items.iter().find(|e| e.key == key)) {
        return library::hero(a, entry);
    }
    let p = a.progress.as_ref();
    let percent = p
        .filter(|v| v.total > 0)
        .map(|v| (v.completed as f32 / v.total as f32 * 100.0).clamp(0.0, 100.0));
    let phase = if a.worker.is_some() {
        ("Scheduler hoạt động · xem hàng đợi", Tone::Neutral)
    } else if p.is_some_and(|v| v.pdf_ready) {
        ("PDF đã sẵn sàng", Tone::Success)
    } else if p.is_some_and(|v| v.total > 0 && v.remaining == 0) {
        ("Đã lưu đủ bản dịch", Tone::Success)
    } else if a.healthy && a.engine.engine == Engine::Workspace {
        ("MCP sẵn sàng • chờ Agent", Tone::Neutral)
    } else if p.is_none() {
        ("Chưa đọc checkpoint", Tone::Neutral)
    } else {
        ("Đang chờ", Tone::Neutral)
    };
    let mut content = column![
        row![
            heading(d, "Tiến trình dịch"),
            Space::new().width(Length::Fill),
            status(d, phase.0, phase.1)
        ]
        .align_y(iced::Alignment::Center),
        body(
            d,
            book_key(a).unwrap_or_else(|| "Chưa chọn sách đã đăng ký".into())
        ),
        row![
            code(
                d,
                percent
                    .map(|v| format!("{v:.1}%"))
                    .unwrap_or_else(|| "—".into())
            )
            .size(40),
            Space::new().width(Length::Fill),
            muted(d, "Tính theo khối văn bản")
        ]
        .align_y(iced::Alignment::Center)
    ]
    .spacing(12);
    if let Some(value) = percent {
        content = content.push(
            progress_bar(0.0..=100.0, value)
                .girth(pro::ui().progress_height as f32)
                .style(move |theme| {
                    if d == Design::Professional {
                        iced::widget::progress_bar::Style {
                            background: pro::color(&pro::ui().disabled_surface).into(),
                            bar: d.primary().into(),
                            border: Border {
                                color: iced_design_framework::runtime_design::rgb(
                                    pro::tokens().border,
                                ),
                                width: 1.0,
                                radius: 6.0.into(),
                            },
                        }
                    } else {
                        iced::widget::progress_bar::primary(theme)
                    }
                }),
        );
    }
    let display = |v: Option<u64>| v.map(|v| v.to_string()).unwrap_or_else(|| "—".into());
    content = content.push(
        row![
            metric(d, "Tổng khối", display(p.map(|v| v.total))),
            metric(d, "Đã lưu", display(p.map(|v| v.completed))),
            metric(d, "Còn lại", display(p.map(|v| v.remaining)))
        ]
        .spacing(12),
    );
    let buttons = if a.worker.is_some() {
        row![
            action(
                d,
                "Tạm dừng hàng đợi",
                (!a.busy).then_some(Message::StopTranslation),
                false,
                false
            ),
            action(
                d,
                "Làm mới (F5)",
                av.refresh.then_some(Message::Refresh),
                false,
                false
            )
        ]
    } else {
        row![
            action(
                d,
                "Cấu hình AI",
                Some(Message::Navigate(Page::Engine)),
                true,
                false
            ),
            action(
                d,
                "Làm mới (F5)",
                av.refresh.then_some(Message::Refresh),
                false,
                false
            )
        ]
    };
    panel(d, content.push(buttons.spacing(8)), true)
}
fn mcp_summary<'a>(a: &'a App) -> Element<'a, Message> {
    let d = a.visual();
    panel(
        d,
        column![
            heading(d, "MCP Server"),
            status(
                d,
                if a.healthy {
                    "Local đã phản hồi"
                } else if a.child.is_some() {
                    "Đang xác minh"
                } else {
                    "Chưa kết nối"
                },
                if a.healthy {
                    Tone::Success
                } else {
                    Tone::Neutral
                }
            ),
            code(d, format!("127.0.0.1:{}", a.port)),
            action(
                d,
                "Mở kết nối MCP",
                Some(Message::Navigate(Page::Connection)),
                false,
                false
            )
        ]
        .spacing(10),
        false,
    )
}
fn tunnel_summary<'a>(a: &'a App) -> Element<'a, Message> {
    let d = a.visual();
    panel(
        d,
        column![
            heading(d, "Public HTTPS"),
            status(
                d,
                if a.tunnel.verified {
                    "HTTPS đã xác minh"
                } else if a.tunnel.active() {
                    "Đang xác minh / retry"
                } else {
                    "Tunnel chưa chạy"
                },
                if a.tunnel.verified {
                    Tone::Success
                } else {
                    Tone::Neutral
                }
            ),
            body(d, a.config.provider.to_string()),
            action(
                d,
                "Quản lý tunnel",
                Some(Message::Navigate(Page::Connection)),
                false,
                false
            )
        ]
        .spacing(10),
        false,
    )
}
fn pdf_panel<'a>(a: &'a App, av: &Available) -> Element<'a, Message> {
    let d = a.visual();
    panel(
        d,
        column![
            heading(d, "Xuất bản PDF"),
            body(
                d,
                if av.open_pdf {
                    "book_vi.pdf đã được tạo."
                } else if av.build {
                    "Đã lưu đủ các khối. Có thể tạo PDF."
                } else {
                    "Chỉ xuất khi toàn bộ khối đã được lưu thành công."
                }
            ),
            row![
                action(
                    d,
                    "Xuất PDF",
                    av.build.then_some(Message::Build),
                    true,
                    false
                ),
                action(
                    d,
                    "Mở PDF",
                    av.open_pdf.then_some(Message::OpenPdf),
                    false,
                    false
                )
            ]
            .spacing(8),
            muted(
                d,
                "Bản dịch và checkpoint được lưu trong thư mục riêng của sách."
            )
        ]
        .spacing(12),
        false,
    )
}
fn dashboard<'a>(a: &'a App, av: &Available) -> Element<'a, Message> {
    let d = a.visual();
    let mut content = column![
        row![
            title(d, "Tổng quan").width(Length::Fill),
            with_icon(
                a,
                Icon::Plus,
                "Thêm PDF",
                av.edit_book.then_some(Message::PickMany),
                true
            )
        ]
        .align_y(iced::Alignment::Center),
        row![body(d, "Sách đang chọn").size(15), book_select(a, av)]
            .spacing(12)
            .align_y(iced::Alignment::Center)
    ]
    .spacing(18);
    // Preserve the user's existing dashboard layout. Adjacent connection sections
    // share a row at the minimum supported desktop width.
    let mut iter = a.layout.sections.iter().peekable();
    while let Some(section) = iter.next() {
        match section {
            Section::Progress => {
                content = content.push(progress(a, av));
                let jobs = a.jobs.iter().filter(|j| queue::current(j));
                let count = jobs.clone().count();
                if count > 0 {
                    let mut preview = column![row![
                        heading(d, format!("Hàng đợi · {count} tác vụ")).width(Length::Fill),
                        action(
                            d,
                            "Xem tất cả",
                            Some(Message::Navigate(Page::Jobs)),
                            false,
                            false
                        )
                    ]
                    .align_y(iced::Alignment::Center)]
                    .spacing(12);
                    for job in jobs.take(2) {
                        preview = preview.push(queue::line(a, job));
                    }
                    content = content.push(panel(d, preview, false));
                }
                let waiting = a
                    .catalog
                    .items
                    .iter()
                    .filter(|e| library::waiting_for_pdf(e));
                let count = waiting.clone().count();
                if count > 0 {
                    let mut ready =
                        column![heading(d, format!("Bản dịch chờ xuất · {count}"))].spacing(10);
                    for entry in waiting.take(3) {
                        ready = ready.push(
                            row![
                                symbol(a, Icon::Pdf, false),
                                body(d, &entry.title).width(Length::Fill),
                                library::export_button(a, entry, av)
                            ]
                            .spacing(10)
                            .align_y(iced::Alignment::Center),
                        );
                    }
                    if count > 3 {
                        ready = ready.push(action(
                            d,
                            "Mở thư viện",
                            Some(Message::Navigate(Page::Setup)),
                            false,
                            false,
                        ));
                    }
                    content = content.push(panel(d, ready, false));
                }
            }
            Section::Pdf => content = content.push(pdf_panel(a, av)),
            Section::Mcp if iter.peek().copied() == Some(&Section::Tunnel) => {
                iter.next();
                content = content.push(row![mcp_summary(a), tunnel_summary(a)].spacing(12));
            }
            Section::Tunnel if iter.peek().copied() == Some(&Section::Mcp) => {
                iter.next();
                content = content.push(row![tunnel_summary(a), mcp_summary(a)].spacing(12));
            }
            Section::Mcp => content = content.push(mcp_summary(a)),
            Section::Tunnel => content = content.push(tunnel_summary(a)),
        }
    }
    let mut monitor = column![
        heading(d, "Tài nguyên hệ thống"),
        muted(
            d,
            "Số liệu toàn máy, không phải giới hạn riêng của worker. Tự cập nhật khi mở Tổng quan."
        )
    ]
    .spacing(8);
    if let Some(s) = a.host_sample {
        if let Some(cpu) = s.cpu_percent {
            monitor = monitor
                .push(body(d, format!("CPU: {:.1}%", cpu)))
                .push(progress_bar(0.0..=100.0, cpu).girth(pro::ui().progress_height as f32));
        } else {
            monitor = monitor.push(body(d, "CPU: không có số liệu"));
        }
        if s.total_bytes > 0 {
            let used = s.total_bytes.saturating_sub(s.available_bytes);
            let pct = 100.0 * used as f32 / s.total_bytes as f32;
            monitor = monitor
                .push(body(
                    d,
                    format!(
                        "RAM: {:.2} / {:.2} GiB (khả dụng {:.2} GiB)",
                        used as f64 / 1073741824.0,
                        s.total_bytes as f64 / 1073741824.0,
                        s.available_bytes as f64 / 1073741824.0
                    ),
                ))
                .push(
                    progress_bar(0.0..=100.0, pct.clamp(0.0, 100.0))
                        .girth(pro::ui().progress_height as f32),
                );
        } else {
            monitor = monitor.push(body(d, "RAM: không có số liệu"));
        }
    } else {
        monitor = monitor.push(muted(
            d,
            "Đang chờ mẫu tài nguyên hoặc hệ điều hành chưa hỗ trợ.",
        ));
    }
    content.push(panel(d, monitor, false)).into()
}
fn ai_engine<'a>(a: &'a App, av: &Available) -> Element<'a, Message> {
    let d = a.visual();
    let engine = a.engine.engine;
    let editable = a.worker.is_none() && !a.busy;
    let key = engine.key();
    let key_present =
        key.is_none_or(|k| std::env::var(k).ok().is_some_and(|s| !s.trim().is_empty()));
    let provider: Element<'a, Message> = if editable {
        choice(d, Engine::ALL.to_vec(), Some(engine), Message::ChooseEngine)
    } else {
        body(d, engine.to_string()).into()
    };
    let provider = labelled(
        d,
        "Nhà cung cấp",
        "Chọn dịch cục bộ hoặc qua dịch vụ AI.",
        provider,
    );
    let mut form = column![].spacing(16);
    if engine == Engine::Workspace {
        form = form.push(provider)
            .push(body(d,"Kết nối ChatGPT Workspace qua MCP. Lịch chạy phụ thuộc vào quyền Workspace và cấu hình Agent."))
            .push(action(d, "Thiết lập MCP",Some(Message::Navigate(Page::Connection)),true,false));
    } else {
        let model = text_field(
            d,
            "Mã mô hình",
            "Dùng mã mô hình có sẵn trên máy chủ hoặc tài khoản.",
            &a.engine.model,
            editable,
            Message::Model,
        );
        form = form.push(row![provider, model].spacing(18));
        if engine == Engine::Ollama {
            form = form.push(text_field(
                d,
                "Địa chỉ máy chủ Ollama",
                "Mặc định chỉ loopback IP. Dùng SSH forwarding hoặc HTTPS có đồng ý rõ ràng.",
                &a.engine.local_url,
                editable,
                Message::LocalUrl,
            ));
        }
        if let Some(k) = key {
            form = form.push(body(d, format!("Biến môi trường · {k}")))
                .push(status(d, if key_present {"Đã thiết lập biến môi trường. Chưa xác thực API."}
                    else {"Không tìm thấy biến môi trường. Backend sẽ kiểm tra kho khóa của hệ điều hành."},
                    if key_present {Tone::Neutral} else {Tone::Warning}))
                .push(muted(d,"Dịch qua nhà cung cấp này sẽ gửi văn bản sách ra ngoài. Dùng secrets set để lưu khóa ngoài tệp JSON."));
        }
        if key.is_some() {
            let check = checkbox(a.cloud_consent).label(
                "Tôi đồng ý gửi nội dung, thuật ngữ và ngữ cảnh (nếu bật) của các job khớp provider/model này đến Cloud API",
            );
            form = form.push(if editable {
                check.on_toggle(Message::CloudConsent)
            } else {
                check
            });
        }
        if engine == Engine::Ollama {
            let check = checkbox(a.remote_consent).label(
                "Cho phép gửi nội dung các job khớp cấu hình đến endpoint Ollama từ xa qua HTTPS",
            );
            form = form.push(if editable {
                check.on_toggle(Message::RemoteConsent)
            } else {
                check
            });
        }
        form = form
            .push(iced::widget::rule::horizontal(1))
            .push(heading(d, "Giới hạn mỗi tác vụ"))
            .push(
                row![
                    text_field(
                        d,
                        "Lượt nhận khối",
                        "Tính cả khối lỗi hoặc bị gián đoạn.",
                        &a.engine.max_chunks,
                        editable,
                        Message::ChunkLimit
                    ),
                    text_field(
                        d,
                        "Lượt gửi HTTP",
                        "Tính cả lần thử lại. Số lượt được giữ sau khi khởi động lại.",
                        &a.engine.max_requests,
                        editable,
                        Message::RequestLimit
                    )
                ]
                .spacing(18),
            )
            .push(muted(
                d,
                "Để trống nếu không giới hạn. Các giá trị này là số lượt, không phải chi phí.",
            ));
        if !valid_limit(&a.engine.max_chunks) || !valid_limit(&a.engine.max_requests) {
            form = form.push(status(
                d,
                "Giới hạn phải là số nguyên 1–10000000 hoặc để trống.",
                Tone::Error,
            ));
        }
        if !av.registered {
            form = form.push(muted(d, "Cần đăng ký sách trước khi bắt đầu dịch."));
        } else if a.child.is_some() {
            form = form.push(muted(
                d,
                "Dừng MCP trước khi chạy worker trực tiếp trên cùng checkpoint.",
            ));
        }
    }
    let mut actions = row![action(
        d,
        "Lưu cấu hình AI",
        Some(Message::SaveEngine),
        true,
        false
    )]
    .spacing(10);
    if a.worker.is_some() {
        actions = actions.push(action(
            d,
            "Tạm dừng hàng đợi",
            (!a.busy).then_some(Message::StopTranslation),
            false,
            true,
        ));
    } else if engine != Engine::Workspace {
        if let Some(key) = book_key(a).filter(|_| av.registered) {
            form = form.push(muted(d, format!("Sách đang chọn · {key}")));
        }
        actions = actions.push(action(
            d,
            "Thêm vào hàng đợi và chạy",
            av.start_worker.then_some(Message::StartTranslation),
            false,
            false,
        ));
    }
    column![
        title(d, "Cấu hình AI"),
        panel(d, form.push(actions), false),
        panel(
            d,
            row![
                column![
                    heading(
                        d,
                        if a.worker.is_some() {
                            "Hàng đợi đang chạy"
                        } else {
                            "Hàng đợi chưa chạy"
                        }
                    ),
                    muted(d, "Tiếp tục các tác vụ đã lưu với giới hạn ban đầu.")
                ]
                .spacing(6)
                .width(Length::Fill),
                action(
                    d,
                    "Xem hàng đợi",
                    Some(Message::Navigate(Page::Jobs)),
                    false,
                    false
                )
            ]
            .align_y(iced::Alignment::Center),
            false
        )
    ]
    .spacing(18)
    .into()
}
fn connection<'a>(a: &'a App, av: &Available) -> Element<'a, Message> {
    let d = a.visual();
    let mcp = if a.healthy {
        "MCP cục bộ đã phản hồi"
    } else if a.child.is_some() {
        "Đang khởi động / chưa phản hồi"
    } else {
        "MCP chưa chạy"
    };
    let tunnel = if a.tunnel.verified {
        "Public HTTPS đã xác minh".into()
    } else if let Some(t) = a.tunnel.retry_at {
        format!(
            "Retry {}/5 — {} giây",
            a.tunnel.attempt,
            t.saturating_duration_since(Instant::now()).as_secs()
        )
    } else if a.tunnel.active() {
        "Đang xác minh HTTPS".into()
    } else {
        "Tunnel chưa chạy".into()
    };
    let providers = if av.change_provider {
        choice(
            d,
            vec![Provider::Ngrok, Provider::Cloudflare, Provider::Quick],
            Some(a.config.provider),
            Message::Provider,
        )
    } else {
        body(d, a.config.provider.to_string()).into()
    };
    column![
        title(d, "Kết nối MCP"),
        muted(d, "Chỉ cần màn hình này nếu sử dụng ChatGPT Workspace."),
        panel(
            d,
            column![
                heading(d, "Máy chủ MCP"),
                status(
                    d,
                    mcp,
                    if a.healthy {
                        Tone::Success
                    } else {
                        Tone::Neutral
                    }
                ),
                path_field(
                    d,
                    "Cổng cục bộ",
                    "Chỉ lắng nghe trên loopback.",
                    &a.port,
                    Field::Port,
                    av.idle,
                    false
                ),
                body(d, "Địa chỉ MCP trên máy này"),
                row![
                    code(d, format!("http://127.0.0.1:{}/mcp", a.port)).width(Length::Fill),
                    action(d, "Sao chép URL", Some(Message::CopyMcp), false, false)
                ]
                .align_y(iced::Alignment::Center)
                .spacing(8),
                muted(d, "ChatGPT cần kết nối từ xa qua HTTPS."),
                row![
                    action(
                        d,
                        "Khởi động MCP",
                        av.idle.then_some(Message::Start),
                        true,
                        false
                    ),
                    action(
                        d,
                        "Dừng MCP",
                        a.child.is_some().then_some(Message::Stop),
                        false,
                        true
                    ),
                    action(
                        d,
                        "Kiểm tra",
                        (!a.probe_busy).then_some(Message::TestMcp),
                        false,
                        false
                    )
                ]
                .spacing(8)
            ]
            .spacing(12),
            false
        ),
        panel(
            d,
            column![
                heading(d, "Truy cập từ xa"),
                status(
                    d,
                    if a.oauth {
                        if a.pending {
                            "OAuth đang chờ URL — công cụ bị khóa"
                        } else {
                            "OAuth bắt buộc — không đồng nghĩa đăng nhập đã thành công"
                        }
                    } else {
                        "Chỉ trên máy này. Không thể mở đường hầm khi chưa có OAuth."
                    },
                    if a.oauth && !a.pending {
                        Tone::Success
                    } else {
                        Tone::Warning
                    }
                ),
                status(
                    d,
                    tunnel,
                    if a.tunnel.verified {
                        Tone::Success
                    } else {
                        Tone::Neutral
                    }
                ),
                labelled(
                    d,
                    "Tunnel Provider",
                    "Dừng MCP và tunnel trước khi thay đổi provider.",
                    providers
                ),
                path_field(
                    d,
                    "Public HTTPS URL",
                    "Ngrok và Quick có thể tự phát hiện URL; Named cần URL đã cấu hình.",
                    &a.public_url,
                    Field::PublicUrl,
                    av.idle && a.config.provider != Provider::Quick,
                    false
                ),
                row![
                    body(
                        d,
                        format!(
                            "Retry có giới hạn: {}",
                            if a.config.retry { "Bật" } else { "Tắt" }
                        )
                    ),
                    action(
                        d,
                        if a.config.retry {
                            "Tắt retry"
                        } else {
                            "Bật retry"
                        },
                        Some(Message::Retry(!a.config.retry)),
                        false,
                        false
                    )
                ]
                .align_y(iced::Alignment::Center)
                .spacing(8),
                row![
                    action(
                        d,
                        "Khởi động tunnel",
                        av.start_tunnel.then_some(Message::StartTunnel),
                        true,
                        false
                    ),
                    action(
                        d,
                        "Dừng tunnel",
                        a.tunnel.active().then_some(Message::StopTunnel),
                        false,
                        true
                    )
                ]
                .spacing(8),
                row![
                    action(
                        d,
                        "Sao chép HTTPS",
                        a.tunnel.verified.then_some(Message::CopyPublic),
                        false,
                        false
                    ),
                    action(
                        d,
                        "Test local + public",
                        (!a.probe_busy).then_some(Message::TestMcp),
                        false,
                        false
                    )
                ]
                .spacing(8),
                muted(d, &a.connection),
                action(d, "Lưu cấu hình", Some(Message::SaveConfig), false, false)
            ]
            .spacing(12),
            true
        )
    ]
    .spacing(u32::from(d.gap()))
    .into()
}
fn appearance<'a>(a: &'a App) -> Element<'a, Message> {
    let d = a.visual();
    let designs = Design::ALL
        .into_iter()
        .chain(a.themes.iter().copied().map(Design::Custom))
        .collect();
    let editor: Element<'a, Message> = if let Design::Custom(t) = a.design {
        column![
            body(d, format!("Bo góc: {}px", t.card_radius)),
            iced::widget::slider(0..=64, t.card_radius, Message::EditRadius),
            body(d, format!("Khoảng cách: {}px", t.gap)),
            iced::widget::slider(4..=48, t.gap, Message::EditGap)
        ]
        .spacing(8)
        .into()
    } else {
        muted(
            d,
            "Import bản sao theme có tên khác để chỉnh token lúc chạy.",
        )
        .into()
    };
    let prefs = a.reader.prefs;
    let change = |next| Some(Message::Interface(Event::Appearance(next)));
    let professional = a.design == Design::Professional;
    let mut controls = column![heading(d, "Chế độ hiển thị")].spacing(14);
    if professional {
        let mut modes = row![].spacing(10);
        for (mode, label, i) in [
            (pro::Mode::System, "Hệ thống", Icon::Monitor),
            (pro::Mode::Light, "Sáng", Icon::Paint),
            (pro::Mode::Dark, "Tối", Icon::Moon),
        ] {
            modes = modes.push(with_icon(
                a,
                i,
                label,
                change(pro::Appearance { mode, ..prefs }),
                prefs.mode == mode,
            ));
        }
        let mut accents = row![].spacing(10);
        for (accent, label) in [
            (pro::Accent::Jade, "Ngọc bích"),
            (pro::Accent::Indigo, "Chàm"),
            (pro::Accent::Clay, "Đất nung"),
        ] {
            let next = pro::Appearance { accent, ..prefs };
            let selected = prefs.accent == accent;
            let color = iced_design_framework::runtime_design::rgb(next.palette(dark(d)).primary);
            let mut control = row![
                container(Space::new().width(16).height(16)).style(move |_| fill(color, 8.)),
                body(d, label).size(14)
            ]
            .spacing(9)
            .align_y(iced::Alignment::Center);
            if selected {
                control = control.push(symbol(a, Icon::Check, true));
            }
            accents = accents.push(
                button(control)
                    .height(44)
                    .padding([11, 14])
                    .style(move |_, s| flat(d, selected, s))
                    .on_press_maybe(change(next)),
            );
        }
        controls = controls
            .push(modes)
            .push(heading(d, "Màu chủ đạo"))
            .push(accents);
    } else {
        controls = controls.push(action(
            d,
            "Dùng Translator Professional để chọn màu và chế độ sáng tối",
            Some(Message::ChangeDesign(Design::Professional)),
            false,
            false,
        ));
    }
    controls = controls.push(
        checkbox(prefs.compact)
            .label("Thu gọn thanh bên")
            .on_toggle(move |compact| {
                Message::Interface(Event::Appearance(pro::Appearance { compact, ..prefs }))
            }),
    );
    let mut content = column![title(d, "Giao diện"), panel(d, controls, false)].spacing(18);
    if let Some(e) = library::featured(a) {
        content = content.push(library::hero(a, e));
    }
    content
        .push(panel(
            d,
            column![
                heading(d, "Chủ đề"),
                choice(d, designs, Some(a.design), Message::ChangeDesign),
                row![
                    action(d, "Nhập chủ đề", Some(Message::ImportTheme), false, false),
                    action(
                        d,
                        "Xuất JSON",
                        (matches!(a.design, Design::Custom(_)) || professional)
                            .then_some(Message::ExportTheme),
                        false,
                        false
                    ),
                    action(
                        d,
                        "Xóa chủ đề",
                        matches!(a.design, Design::Custom(_)).then_some(Message::RemoveTheme),
                        false,
                        true
                    )
                ]
                .spacing(8),
                muted(d, format!("{} / 32 chủ đề tùy chỉnh", a.themes.len())),
                editor
            ]
            .spacing(12),
            false,
        ))
        .push(panel(
            d,
            column![
                heading(d, "Bố cục Tổng quan"),
                row![
                    action(d, "Đảo thứ tự", Some(Message::ReverseLayout), false, false),
                    action(
                        d,
                        "Khôi phục mặc định",
                        Some(Message::ResetLayout),
                        false,
                        false
                    )
                ]
                .spacing(8)
            ]
            .spacing(12),
            false,
        ))
        .into()
}
fn help<'a>(a: &'a App) -> Element<'a, Message> {
    let d = a.visual();
    let mut steps = column![heading(d, "Bắt đầu nhanh")].spacing(14);
    for (i, (page, label)) in [
        (Page::Setup, "Thêm một hoặc nhiều PDF vào thư viện."),
        (
            Page::Engine,
            "Chọn mô hình và đặt giới hạn. Với ChatGPT Workspace, hãy thiết lập MCP.",
        ),
        (
            Page::Jobs,
            "Chọn sách trong thư viện, bắt đầu dịch và theo dõi hàng đợi.",
        ),
        (
            Page::Workspace,
            "Đối chiếu với bản gốc. Xuất PDF sau khi đã lưu đủ các khối.",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        steps = steps.push(
            row![
                container(body(d, (i + 1).to_string()).color(d.primary()))
                    .center(32)
                    .style(move |_| fill(tint(d), 16.)),
                body(d, label).width(Length::Fill),
                tool(
                    a,
                    Icon::Right,
                    "Mở màn hình",
                    Message::Navigate(page),
                    false
                )
            ]
            .align_y(iced::Alignment::Center)
            .spacing(12),
        );
    }
    let mut keys = column![heading(d, "Phím tắt")].spacing(10);
    for (key, desc) in [
        ("Ctrl + K", "Mở lệnh nhanh. Nhấn Enter để chạy lệnh nội bộ."),
        ("Esc", "Đóng hộp thoại"),
        (
            "Alt + 1 … 9",
            "Chuyển màn hình. Alt + 8 mở hàng đợi, Alt + 9 mở hiệu đính.",
        ),
        ("F1 / F5", "Trợ giúp / Làm mới"),
        ("Tab / Shift + Tab", "Chuyển trường nhập"),
    ] {
        keys =
            keys.push(row![code(d, key).width(172), body(d, desc).width(Length::Fill)].spacing(10));
    }
    column![
        title(d, "Trợ giúp"),
        panel(d, steps, false),
        panel(
            d,
            keys.push(code(d, super::commands::HELP))
                .push(muted(
                    d,
                    "Lệnh chỉ chạy trong ứng dụng. Không nhập khóa API hoặc mật khẩu."
                ))
                .push(action(
                    d,
                    "Sao chép hướng dẫn cho Agent",
                    Some(Message::CopyInstructions),
                    false,
                    false
                )),
            false
        )
    ]
    .spacing(18)
    .into()
}

fn security(a: &App) -> Element<'_, Message> {
    let d = a.visual();
    let mode = if a.oauth && a.pending {
        "Đang chờ URL. Các công cụ đã bị khóa."
    } else if a.oauth && a.healthy {
        "Đã kiểm tra yêu cầu OAuth. Chưa xác thực bằng token thật."
    } else if a.healthy {
        "Chỉ chẩn đoán cục bộ. Các công cụ dữ liệu đã bị khóa."
    } else {
        "MCP chưa được xác minh"
    };
    let permission = |icon, label: &str, value: &str| {
        row![
            symbol(a, icon, false),
            body(d, label).font(d.head()).width(210),
            muted(d, value).width(Length::Fill)
        ]
        .align_y(iced::Alignment::Center)
        .spacing(12)
    };
    let allowed = |on| {
        if on {
            "Đã cho phép trong phiên này"
        } else {
            "Chưa cho phép trong phiên này"
        }
    };
    column![
        title(d,"Bảo mật"),
        panel(d,column![
            heading(d,"Quyền truy cập"),
            permission(Icon::Monitor,"Máy chủ MCP",if a.healthy {"Đã phản hồi"} else {"Chưa xác minh"}),
            permission(Icon::Link,"Mạng công khai",if a.tunnel.verified {"Đã kiểm tra HTTPS, yêu cầu xác thực và metadata"} else {"Chưa xác minh HTTPS"}),
            permission(Icon::Cpu,"Gửi tới AI đám mây",allowed(a.cloud_consent)),
            permission(Icon::Cpu,"Ollama từ xa",allowed(a.remote_consent)),
            permission(Icon::Lock,"Xác thực OAuth",mode),
            row![
                action(d,"Kiểm tra MCP",(!a.probe_busy).then_some(Message::TestMcp),true,false),
                action(d,"Quản lý kết nối",Some(Message::Navigate(Page::Connection)),false,false)
            ].spacing(10)
        ].spacing(16),false),
        panel(d,column![
            heading(d,"Thông tin xác thực"),
            body(d,"Dùng kho khóa của hệ điều hành hoặc biến môi trường. Không nhập khóa API vào ô lệnh nhanh."),
            code(d,"cargo run -p ai-book-translator -- secrets set GEMINI_API_KEY"),
            code(d,"cargo run -p ai-book-translator -- secrets status GEMINI_API_KEY"),
            muted(d,"Hỗ trợ Windows Credential Manager và Linux Secret Service.")
        ].spacing(10),false),
        panel(d,column![
            heading(d,"Bảo vệ dữ liệu"),
            body(d,"PDF được xử lý trong tiến trình riêng. Giới hạn mỗi tệp là 256 MiB và 5.000 trang."),
            muted(d,"BOOK_MIN_AVAILABLE_MIB kiểm tra RAM trước khi nhận việc. Tiến trình vẫn có thể dùng thêm RAM. Dịch vụ Linux có giới hạn cgroup. Windows chưa có Job Object. Chỉ mở PDF không tin cậy trong môi trường cô lập.")
        ].spacing(10),false),
        panel(d,column![
            heading(d,"Kiểm tra trước phát hành"),
            status(d,"Chưa xác minh bản dựng và kết quả kiểm toán trên máy này",Tone::Warning),
            code(d,"cargo test --workspace --locked\ncargo audit\ncargo deny check\ngitleaks git --redact"),
            muted(d,"Chạy với Cargo.lock của bản phát hành theo SECURITY.md và security/SECURITY-REPORT.md.")
        ].spacing(10),false)
    ].spacing(18).into()
}
fn job_label(j: &Job) -> (&'static str, Tone) {
    match j.state.as_str() {
        "queued" => ("Đang chờ", Tone::Neutral),
        "running" if j.control == "pause" => ("Chờ tạm dừng", Tone::Warning),
        "running" if j.control == "cancel" => ("Đã yêu cầu hủy", Tone::Warning),
        "running" => ("Đang chạy (đã lưu)", Tone::Neutral),
        "paused" => ("Tạm dừng", Tone::Warning),
        "failed" => ("Lỗi · cần tiếp tục", Tone::Error),
        "limited" => ("Đã hết ngân sách job", Tone::Warning),
        "cancelled" => ("Đã hủy job", Tone::Neutral),
        "completed" => ("Hoàn tất", Tone::Success),
        _ => ("Không rõ", Tone::Warning),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quick_availability_checks_still_require_consent_and_valid_limits() {
        let dir = tempfile::tempdir().unwrap();
        let demo = dir.path().join("work/demo");
        std::fs::create_dir_all(&demo).unwrap();
        std::fs::write(demo.join("config.json"), r#"{"book_id":"demo"}"#).unwrap();
        let mut a = App::from_root(dir.path().into());
        a.work = "work/demo".into();
        a.catalog.items = crate::catalog::scan(&dir.path().join("work")).unwrap();
        a.catalog.selected.insert("demo".into());
        a.engine.model = "demo".into();
        a.catalog.items[0].progress = Ok(crate::Progress {
            total: 1,
            remaining: 1,
            ..Default::default()
        });
        let enabled = |a: &App| {
            let av = Available::new(a);
            (av.start_worker, av.batch_worker)
        };
        assert_eq!(enabled(&a), (false, false)); // Workspace
        a.engine.engine = Engine::Openai;
        assert_eq!(enabled(&a), (false, false));
        a.cloud_consent = true;
        assert_eq!(enabled(&a), (true, true));
        a.engine.max_chunks = "0".into();
        assert_eq!(enabled(&a), (false, false));
        a.engine.max_chunks = "5".into();
        a.catalog.selected.clear();
        assert_eq!(enabled(&a), (true, false));
        std::fs::remove_file(demo.join("config.json")).unwrap();
        assert_eq!(enabled(&a), (false, false));
    }
}
