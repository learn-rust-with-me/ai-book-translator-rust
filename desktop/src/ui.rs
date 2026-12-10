//! Desktop presentation. No API calls or process launches in view functions.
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
        let registered = resolve(&a.root, &a.work).join("config.json").is_file();
        let model_ready = !a.engine.model.trim().is_empty();
        let consent_ready = if a.engine.engine.key().is_some() {
            a.cloud_consent
        } else if a.engine.engine == Engine::Ollama {
            security_core::ollama_url(&a.engine.local_url, a.remote_consent).is_ok()
        } else {
            true
        };
        Self {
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
            start_worker: idle
                && registered
                && a.engine.engine != Engine::Workspace
                && model_ready
                && consent_ready
                && valid_limit(&a.engine.max_chunks)
                && valid_limit(&a.engine.max_requests),
            batch_worker: idle
                && !a.catalog.ready_selection().is_empty()
                && a.engine.engine != Engine::Workspace
                && model_ready
                && consent_ready
                && valid_limit(&a.engine.max_chunks)
                && valid_limit(&a.engine.max_requests),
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

pub(super) fn body<'a>(d: Design, value: impl Into<String>) -> iced::widget::Text<'a> {
    text(value.into())
        .font(d.body())
        .size(u32::from(pro::ui().body_size))
        .shaping(iced::widget::text::Shaping::Advanced)
}
pub(super) fn muted<'a>(d: Design, value: impl Into<String>) -> iced::widget::Text<'a> {
    body(d, value)
        .size(u32::from(pro::ui().small_size))
        .color(if d == Design::Professional {
            pro::color(&pro::ui().muted)
        } else {
            d.ink()
        })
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
    // The shared framework produces a 44-logical-pixel target; no icon-only buttons.
    components::action(d, label, msg, primary, danger)
}
pub(super) fn panel<'a>(
    d: Design,
    content: impl Into<Element<'a, Message>>,
    emphasized: bool,
) -> Element<'a, Message> {
    container(content)
        .padding(if d == Design::Professional {
            pro::ui().card_padding
        } else {
            d.gap()
        })
        .width(Length::Fill)
        .style(move |_| d.panel(emphasized))
        .into()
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
        (d.ink(), d.background())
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
    let d = a.design;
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
    labelled(
        d,
        "Sách trong thư viện",
        "Chọn sách để khôi phục checkpoint riêng.",
        choice(d, a.books.clone(), book_key(a), Message::SelectBook),
    )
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
    let d = a.design;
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
    let d = a.design;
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
    let d = a.design;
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
    let d = a.design;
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
    let d = a.design;
    let mut content = column![
        title(d, "Tổng quan"),
        muted(
            d,
            "Theo dõi công việc dịch và các kết nối trong một không gian."
        ),
        row![
            body(d, format!("AI: {}", a.engine.engine)),
            Space::new().width(Length::Fill),
            action(
                d,
                "+ Đăng ký sách",
                Some(Message::Navigate(Page::Setup)),
                true,
                false
            )
        ]
        .align_y(iced::Alignment::Center),
        book_select(a, av)
    ]
    .spacing(u32::from(d.gap()));
    // Preserve the user's existing dashboard layout. Adjacent connection sections
    // share a row at the minimum supported desktop width.
    let mut iter = a.layout.sections.iter().peekable();
    while let Some(section) = iter.next() {
        match section {
            Section::Progress => content = content.push(progress(a, av)),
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
fn cover_view<'a>(a: &'a App, e: &'a Entry) -> Element<'a, Message> {
    let d = a.design;
    let art: Element<'a, Message> = if let Some(path) = &e.cover {
        image(image::Handle::from_path(path.clone()))
            .width(Length::Fixed(pro::ui().library_cover_width as f32))
            .height(Length::Fixed(pro::ui().library_cover_height as f32))
            .content_fit(ContentFit::Contain)
            .into()
    } else {
        let label = if a.catalog.cover_errors.contains_key(&e.key) {
            "Không có bìa"
        } else {
            "Đang chờ bìa"
        };
        column![code(d, "PDF").size(24), muted(d, label)]
            .spacing(8)
            .align_x(iced::Alignment::Center)
            .into()
    };
    container(art)
        .width(Length::Fill)
        .height(Length::Fixed(pro::ui().library_cover_area as f32))
        .align_x(iced::alignment::Horizontal::Center)
        .align_y(iced::alignment::Vertical::Center)
        .style(move |_| container::Style {
            background: Some(d.background().into()),
            ..Default::default()
        })
        .into()
}
fn book_tile<'a>(a: &'a App, e: &'a Entry, av: &Available) -> Element<'a, Message> {
    let d = a.design;
    let selected = a.catalog.selected.contains(&e.key);
    let active = book_key(a).as_deref() == Some(e.key.as_str());
    let job = a.jobs.iter().find(|j| j.book_key == e.key);
    let (phase, tone) = if let Some(j) =
        job.filter(|j| matches!(j.state.as_str(), "queued" | "running" | "paused" | "failed"))
    {
        job_label(j)
    } else {
        match &e.progress {
            Err(_) => ("Lỗi checkpoint", Tone::Error),
            Ok(p) if p.pdf_ready => ("PDF đã sẵn sàng", Tone::Success),
            Ok(p) if p.total > 0 && p.remaining == 0 => ("Chờ xuất PDF", Tone::Success),
            Ok(p) if p.completed == 0 => ("Chưa dịch", Tone::Neutral),
            Ok(_) => ("Đã lưu một phần", Tone::Neutral),
        }
    };
    let mut details = column![
        action(
            d,
            if selected {
                "✓ Đã chọn — Bỏ chọn"
            } else {
                "Chọn sách"
            },
            Some(Message::SelectCatalog(e.key.clone(), !selected)),
            selected,
            false
        ),
        cover_view(a, e),
        body(d, &e.title).size(16).font(d.head()),
        status(d, phase, tone),
        muted(
            d,
            if active {
                "Checkpoint đang chọn"
            } else {
                "Checkpoint riêng"
            }
        ),
    ]
    .spacing(8)
    .width(Length::Fill);
    if let Ok(p) = &e.progress {
        let pct = if p.total > 0 {
            (100.0 * p.completed as f32 / p.total as f32).clamp(0.0, 100.0)
        } else {
            0.0
        };
        details = details
            .push(code(d, format!("{pct:.1}%")).size(22))
            .push(
                progress_bar(0.0..=100.0, pct)
                    .girth(12.0)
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
            )
            .push(muted(
                d,
                format!(
                    "{} / {} khối · {} còn lại",
                    p.completed, p.total, p.remaining
                ),
            ));
    } else if let Err(e) = &e.progress {
        details = details.push(muted(d, format!("Không đọc được tiến độ: {e}")));
    }
    if let Some(j) = job {
        details = details.push(muted(
            d,
            format!("Job #{} · {} · {}", j.id, job_label(j).0, j.spec.engine),
        ));
    }
    if let Some(err) = a.catalog.cover_errors.get(&e.key) {
        details = details.push(muted(d, format!("Bìa PDF: {err}")));
    }
    if let Some(m) = &e.analysis {
        details = details.push(muted(
            d,
            format!(
                "{} trang · OCR {} · {} khối giữ nguyên",
                m.pages, m.ocr, m.preserved
            ),
        ));
        if m.review > 0 {
            details = details.push(status(
                d,
                format!("{} trang cần đối chiếu", m.review),
                Tone::Warning,
            ));
        }
        details = details.push(action(
            d,
            "Chỉ mục PDF (JSON)",
            Some(Message::OpenDocumentIndex(e.key.clone())),
            false,
            false,
        ));
    }
    if let Some(q) = &e.quality {
        details = details.push(muted(
            d,
            format!(
                "QA: {} khối đã kiểm tra · {} tái sử dụng",
                q.checked, q.reused
            ),
        ));
        if let Ok(p) = &e.progress {
            let preserved = e.analysis.as_ref().map(|m| m.preserved).unwrap_or(0);
            let legacy = p
                .completed
                .saturating_sub(q.checked)
                .saturating_sub(preserved);
            if legacy > 0 {
                details = details.push(muted(d, format!("{} khối cũ chưa có QA", legacy)));
            }
        }
        if q.flagged > 0 {
            details = details.push(status(
                d,
                format!("{} khối cần hiệu đính", q.flagged),
                Tone::Warning,
            ));
        }
    } else {
        details = details.push(muted(d, "QA: chưa có báo cáo"));
    }
    let ready = e.progress.as_ref().is_ok_and(|p| p.pdf_ready);
    details = details
        .push(
            row![
                action(
                    d,
                    "Mở gốc",
                    e.pdf(false)
                        .is_file()
                        .then_some(Message::OpenBook(e.key.clone(), false)),
                    false,
                    false
                ),
                action(
                    d,
                    "Mở dịch",
                    ready.then_some(Message::OpenBook(e.key.clone(), true)),
                    false,
                    false
                )
            ]
            .spacing(6),
        )
        .push(action(
            d,
            "Xem checkpoint",
            av.edit_book.then_some(Message::SelectBook(e.key.clone())),
            false,
            false,
        ))
        .push(action(
            d,
            "Mở không gian hiệu đính",
            Some(Message::Workspace(super::workspace::Message::Open(
                e.key.clone(),
            ))),
            true,
            false,
        ));
    container(details)
        .padding(if d == Design::Professional {
            pro::ui().library_card_padding
        } else {
            d.gap()
        })
        .width(Length::Fixed(pro::ui().library_card_width as f32))
        .style(move |_| d.panel(selected || active))
        .into()
}
fn library<'a>(a: &'a App, av: &Available) -> Element<'a, Message> {
    let d = a.design;
    let c = &a.catalog;
    let all = c.items.len();
    let finished = c
        .items
        .iter()
        .filter(|e| e.progress.as_ref().is_ok_and(|p| p.pdf_ready))
        .count();
    let selected = c.selected.len();
    let qa = c.items.iter().filter_map(|e| e.quality.as_ref()).fold(
        (0u64, 0u64, 0u64),
        |(a, b, c), q| {
            (
                a.saturating_add(q.checked),
                b.saturating_add(q.flagged),
                c.saturating_add(q.reused),
            )
        },
    );
    let mut content=column![title(d,"Thư viện sách"),muted(d,format!("{all} sách · {finished} PDF hoàn thành · {selected} đã chọn")),muted(d,format!("QA thư viện: {} khối đã kiểm tra · {} cần hiệu đính · {} tái sử dụng",qa.0,qa.1,qa.2)),
        row![action(d,"+ Thêm nhiều PDF",av.edit_book.then_some(Message::PickMany),true,false),action(d,"Làm mới (F5)",av.refresh.then_some(Message::Refresh),false,false)].spacing(8),
        row![container(text_field(d,"Tìm sách","Theo tên tệp hoặc checkpoint.",&c.query,true,Message::CatalogQuery)).width(Length::FillPortion(2)),container(labelled(d,"Bộ lọc","Theo trạng thái PDF.",choice(d,Filter::ALL.to_vec(),Some(c.filter),Message::CatalogFilter))).width(Length::FillPortion(1))].spacing(12),
        row![action(d,"Chọn tất cả theo lọc",(!c.filtered().is_empty()).then_some(Message::SelectAllCatalog),false,false),action(d,"Bỏ chọn tất cả",(!c.selected.is_empty()).then_some(Message::ClearCatalogSelection),false,false)].spacing(8),
        muted(d,format!("Đã chọn {selected} sách trên mọi trang · {} đủ điều kiện chạy. Tiến độ theo khối văn bản.",c.ready_selection().len())),
    ].spacing(10);
    content=content.push(muted(d,if std::env::var_os("BOOK_OCR_EXECUTABLE").is_some(){"OCR cục bộ đã cấu hình (chưa kiểm tra executable). Quá trình nhập sách scan có thể mất nhiều thời gian."}else{"OCR tùy chọn: chưa thiết lập BOOK_OCR_EXECUTABLE. Xem README để nhập sách scan."}));
    if !c.import_summary.is_empty() {
        let mut report = column![body(d, &c.import_summary)].spacing(6);
        for e in &c.import_errors {
            report = report.push(muted(d, e));
        }
        content = content.push(panel(d, report, false));
    }
    if let Some(err) = &c.scan_error {
        content = content.push(status(d, format!("Lỗi đọc thư viện: {err}"), Tone::Error));
    }
    if a.worker.is_some() {
        content = content.push(panel(
            d,
            column![
                body(
                    d,
                    format!(
                        "Scheduler đang hoạt động · {} job chờ",
                        a.jobs.iter().filter(|j| j.state == "queued").count()
                    )
                ),
                row![
                    action(
                        d,
                        "Xem hàng đợi",
                        Some(Message::Navigate(Page::Jobs)),
                        true,
                        false
                    ),
                    action(
                        d,
                        "Tạm dừng tất cả",
                        (!a.busy).then_some(Message::StopTranslation),
                        false,
                        false
                    )
                ]
                .spacing(8)
            ]
            .spacing(8),
            true,
        ));
    } else if a.engine.engine == Engine::Workspace {
        content=content.push(panel(d,column![body(d,"ChatGPT Workspace (MCP)"),muted(d,"Sao chép danh sách đã chọn cho Agent. MCP vẫn có thể thấy các sách đã đăng ký; nút này không tự kích hoạt ChatGPT."),action(d,"Sao chép danh sách cho Agent",(!c.selected.is_empty()).then_some(Message::CopySelected),true,false)].spacing(8),false));
    } else {
        content=content.push(panel(d,column![body(d,format!("Dịch bằng {} · {}",a.engine.engine,a.engine.model)),muted(d,if a.engine.max_chunks.trim().is_empty(){"Dịch lần lượt từng sách; giới hạn HTTP (nếu có) vẫn áp dụng. Tự xuất PDF khi đủ nội dung.".to_owned()}else{format!("Ngân sách {} lượt nhận khối cho MỖI job, kể cả lỗi/crash. Kiểm tra Cấu hình AI trước khi chạy.",a.engine.max_chunks)}),row![action(d,"Dịch các sách đã chọn",av.batch_worker.then_some(Message::StartSelected),true,false),action(d,"Cấu hình AI",Some(Message::Navigate(Page::Engine)),false,false)].spacing(8)].spacing(8),false));
    }
    if !c.cover_errors.is_empty() {
        content = content.push(
            row![
                muted(
                    d,
                    "Một số bìa chưa tạo được. Cài PDFium theo README rồi thử lại."
                )
                .width(Length::Fill),
                action(
                    d,
                    "Thử lại bìa",
                    (!c.cover_busy).then_some(Message::RetryCovers),
                    false,
                    false
                )
            ]
            .spacing(8)
            .align_y(iced::Alignment::Center),
        );
    }
    let visible = c.visible();
    if visible.is_empty() {
        content=content.push(panel(d,column![heading(d,if c.scanning{"Đang đọc thư viện…"}else{"Không có sách phù hợp"}),muted(d,"Thêm PDF hoặc thay đổi bộ lọc. Sách scan: cấu hình BOOK_OCR_EXECUTABLE để OCR cục bộ (xem README).")].spacing(8),false));
    } else {
        let mut cards = iced::widget::Row::new()
            .spacing(u32::from(pro::ui().library_grid_gap))
            .width(Length::Fill);
        for e in visible {
            cards = cards.push(book_tile(a, e, av));
        }
        content = content.push(cards.wrap());
    }
    content = content.push(
        row![
            action(
                d,
                "Trang trước",
                (c.page > 0).then_some(Message::CatalogPage(c.page.saturating_sub(1))),
                false,
                false
            ),
            body(d, format!("Trang {} / {}", c.page + 1, c.page_count())),
            action(
                d,
                "Trang sau",
                (c.page + 1 < c.page_count()).then_some(Message::CatalogPage(c.page + 1)),
                false,
                false
            )
        ]
        .spacing(12)
        .align_y(iced::Alignment::Center),
    );
    content.push(panel(d,column![heading(d,"Checkpoint và cấu hình nâng cao"),muted(d,format!("Thư viện: {}",super::library_parent(a).display())),path_field(d,"Font xuất PDF","TTF hỗ trợ đầy đủ dấu tiếng Việt; dùng cho các sách mới.",&a.font,Field::Font,av.edit_book,true),path_field(d,"Thư mục checkpoint đang chọn","Thư viện là thư mục cha của checkpoint. Chọn checkpoint cũ hoặc dùng một đường dẫn sách mới.",&a.work,Field::Work,av.edit_book,true),path_field(d,"PDF nguồn (đăng ký từng sách theo đường dẫn cũ)","Tùy chọn. Thư mục checkpoint mới phải chưa tồn tại.",&a.source,Field::Source,av.edit_book,true),action(d,"Đăng ký một sách",av.register.then_some(Message::Init),false,false),path_field(d,"Rust backend executable","Build toàn bộ Cargo workspace trước khi chạy.",&a.backend,Field::Backend,av.idle,true),action(d,"Lưu cấu hình",Some(Message::SaveConfig),false,false)].spacing(12),false)).into()
}
fn ai_engine<'a>(a: &'a App, av: &Available) -> Element<'a, Message> {
    let d = a.design;
    let engine = a.engine.engine;
    let editable = a.worker.is_none() && !a.busy;
    let key = engine.key();
    let key_present =
        key.is_none_or(|k| std::env::var(k).ok().is_some_and(|s| !s.trim().is_empty()));
    let mut form = column![
        heading(d, "Nhà cung cấp mô hình"),
        if editable {
            choice(d, Engine::ALL.to_vec(), Some(engine), Message::ChooseEngine)
        } else {
            body(d, engine.to_string()).into()
        }
    ]
    .spacing(12);
    if engine == Engine::Workspace {
        form=form.push(body(d,"Dùng ChatGPT Workspace qua MCP. Việc tự động chạy nhiều phiên phụ thuộc lịch Agent và quyền Workspace.")).push(action(d,"Thiết lập MCP",Some(Message::Navigate(Page::Connection)),true,false));
    } else {
        form = form.push(text_field(
            d,
            "Model ID",
            "Nhập ID model thực tế được máy chủ hoặc tài khoản hỗ trợ.",
            &a.engine.model,
            editable,
            Message::Model,
        ));
        if engine == Engine::Ollama {
            form = form.push(text_field(
                d,
                "Ollama base URL",
                "Mặc định chỉ loopback IP. Dùng SSH forwarding hoặc HTTPS có đồng ý rõ ràng.",
                &a.engine.local_url,
                editable,
                Message::LocalUrl,
            ));
        }
        if let Some(k) = key {
            form=form.push(body(d,format!("Biến môi trường: {k}"))).push(status(d,if key_present{"Đã thiết lập biến môi trường (chưa xác thực API)"}else{"Không có biến môi trường — backend sẽ thử OS keyring"},if key_present{Tone::Neutral}else{Tone::Warning})).push(muted(d,"Văn bản sách sẽ được gửi đến nhà cung cấp này. Key có thể được lưu qua lệnh secrets set, không lưu vào JSON."));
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
        form = form.push(text_field(
            d,
            "Ngân sách lượt nhận khối / job",
            "Tính cả khối thất bại hoặc bị gián đoạn; để trống = không giới hạn lượt nhận.",
            &a.engine.max_chunks,
            editable,
            Message::ChunkLimit,
        ));
        form=form.push(text_field(d,"Ngân sách HTTP attempts / job","Tính cả retry, giữ nguyên sau restart; để trống = không giới hạn. Không phải số tiền USD.",&a.engine.max_requests,editable,Message::RequestLimit));
        if !valid_limit(&a.engine.max_chunks) || !valid_limit(&a.engine.max_requests) {
            form = form.push(status(
                d,
                "Giới hạn phải là số nguyên 1–10000000 hoặc để trống.",
                Tone::Error,
            ));
        }
        form = form.push(
            row![
                action(
                    d,
                    "Thêm job và chạy",
                    av.start_worker.then_some(Message::StartTranslation),
                    true,
                    false
                ),
                action(
                    d,
                    "Tạm dừng hàng đợi",
                    (a.worker.is_some() && !a.busy).then_some(Message::StopTranslation),
                    false,
                    true
                )
            ]
            .spacing(8),
        );
        if !resolve(&a.root, &a.work).join("config.json").is_file() {
            form = form.push(muted(d, "Cần đăng ký sách trước khi bắt đầu dịch."));
        } else if a.child.is_some() {
            form = form.push(muted(
                d,
                "Dừng MCP trước khi chạy worker trực tiếp trên cùng checkpoint.",
            ));
        }
    }
    column![
        title(d, "Cấu hình AI"),
        muted(
            d,
            "Chọn cách dịch phù hợp với hạ tầng, quyền truy cập và ngân sách."
        ),
        panel(
            d,
            form.push(action(
                d,
                "Lưu cấu hình AI",
                Some(Message::SaveEngine),
                false,
                false
            )),
            true
        ),
        panel(
            d,
            column![
                heading(d, "Trạng thái worker"),
                status(
                    d,
                    if a.worker.is_some() {
                        "Đang chạy"
                    } else {
                        "Không chạy"
                    },
                    if a.worker.is_some() {
                        Tone::Success
                    } else {
                        Tone::Neutral
                    }
                ),
                muted(
                    d,
                    "Xem Hàng đợi để tiếp tục job đã lưu; ngân sách cũ không tự đặt lại."
                )
            ]
            .spacing(12),
            false
        )
    ]
    .spacing(u32::from(d.gap()))
    .into()
}
fn connection<'a>(a: &'a App, av: &Available) -> Element<'a, Message> {
    let d = a.design;
    let mcp = if a.healthy {
        "Local MCP đã phản hồi"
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
                heading(d, "1. MCP Server cục bộ"),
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
                    "Port MCP",
                    "Chỉ lắng nghe trên loopback.",
                    &a.port,
                    Field::Port,
                    av.idle,
                    false
                ),
                body(d, "Local MCP URL"),
                row![
                    code(d, format!("http://127.0.0.1:{}/mcp", a.port)).width(Length::Fill),
                    action(d, "Sao chép URL", Some(Message::CopyMcp), false, false)
                ]
                .align_y(iced::Alignment::Center)
                .spacing(8),
                muted(d, "Địa chỉ local không dùng trực tiếp trong ChatGPT."),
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
                heading(d, "2. Bảo mật và Tunnel Manager"),
                status(
                    d,
                    if a.oauth {
                        if a.pending {
                            "OAuth đang chờ URL — công cụ bị khóa"
                        } else {
                            "OAuth bắt buộc — không đồng nghĩa đăng nhập đã thành công"
                        }
                    } else {
                        "Local only — không được mở tunnel"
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
    let d = a.design;
    let designs = Design::ALL
        .into_iter()
        .chain(a.themes.iter().copied().map(Design::Custom))
        .collect();
    let editor: Element<'a, Message> = if let Design::Custom(t) = d {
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
    column![title(d,"Giao diện"),muted(d,"Đổi theme không ảnh hưởng đến tiến trình dịch hoặc kết nối."),panel(d,column![heading(d,"Design System"),choice(d,designs,Some(d),Message::ChangeDesign),muted(d,"Translator Professional là giao diện mặc định được kiểm tra tương phản. Theme cũ và theme import không mặc nhiên đạt AA."),row![action(d,"Import theme",Some(Message::ImportTheme),true,false),action(d,"Xuất JSON",(matches!(d,Design::Custom(_))||d==Design::Professional).then_some(Message::ExportTheme),false,false),action(d,"Xóa theme",matches!(d,Design::Custom(_)).then_some(Message::RemoveTheme),false,true)].spacing(8),muted(d,format!("{} / 32 theme tùy chỉnh",a.themes.len())),editor].spacing(12),false),panel(d,column![heading(d,"Bố cục dashboard"),row![action(d,"Đảo thứ tự",Some(Message::ReverseLayout),false,false),action(d,"Khôi phục mặc định",Some(Message::ResetLayout),false,false)].spacing(8)].spacing(12),false),panel(d,column![heading(d,"Xem trước component"),body(d,"Văn bản tiếng Việt • 0123456789"),status(d,"Đã hoàn thành — ví dụ",Tone::Success),status(d,"Cần kiểm tra — ví dụ",Tone::Warning),status(d,"Lỗi kết nối — ví dụ",Tone::Error),row![action(d,"Primary",Some(Message::Navigate(Page::Appearance)),true,false),action(d,"Secondary",Some(Message::Navigate(Page::Appearance)),false,false),action(d,"Disabled",None,false,false)].spacing(8)].spacing(12),true)].spacing(u32::from(d.gap())).into()
}
fn help<'a>(a: &'a App) -> Element<'a, Message> {
    let d = a.design;
    column![title(d,"Trợ giúp"),panel(d,column![heading(d,"Bắt đầu nhanh"),body(d,"1. Đăng ký PDF hoặc chọn checkpoint trong Thư viện sách."),body(d,"2. Chọn Ollama, OpenAI, Gemini hoặc Claude trong Cấu hình AI. Hoặc dùng MCP nếu có quyền Workspace."),body(d,"3. Chọn sách, thêm job và theo dõi Hàng đợi (Alt+8). PDF chỉ xuất khi hoàn thành."),action(d,"Sao chép Agent Instructions",Some(Message::CopyInstructions),false,false)].spacing(12),false),panel(d,column![heading(d,"Bàn phím"),body(d,"Alt+1…9: chuyển mục; F1: trợ giúp; F5: làm mới; Tab / Shift+Tab: chuyển trường nhập; Ctrl+K: chọn ô lệnh."),muted(d,"Nhập một lệnh và nhấn Enter. Đây là lệnh nội bộ, không phải terminal và không thực thi shell."),code(d,super::commands::HELP),muted(d,"Không nhập API key hoặc bí mật vào ô lệnh.")].spacing(12),false)].spacing(u32::from(d.gap())).into()
}

fn security(a: &App) -> Element<'_, Message> {
    let d = a.design;
    let mode = if a.oauth && a.pending {
        "OAuth đang chờ URL — tool bị khóa"
    } else if a.oauth && a.healthy {
        "OAuth challenge đã kiểm tra; chưa xác thực token thật"
    } else if a.healthy {
        "Local diagnostics — tool dữ liệu bị khóa"
    } else {
        "MCP chưa được xác minh"
    };
    column![title(d,"Security Center"),muted(d,"Kiểm tra trạng thái thực tế. Không phải chứng nhận security audit."),
        panel(d,column![heading(d,"Kết nối và quyền truy cập"),body(d,mode),body(d,if a.tunnel.verified{"HTTPS + challenge + metadata đã kiểm tra"}else{"Public HTTPS chưa xác minh"}),action(d,"Kiểm tra MCP",(!a.probe_busy).then_some(Message::TestMcp),true,false),action(d,"Quản lý kết nối",Some(Message::Navigate(Page::Connection)),false,false)].spacing(12),true),
        panel(d,column![heading(d,"Quản lý bí mật"),body(d,"OS keyring hoặc biến môi trường. Không nhập secret vào Command Bar."),code(d,"cargo run -p ai-book-translator -- secrets set GEMINI_API_KEY"),code(d,"cargo run -p ai-book-translator -- secrets status GEMINI_API_KEY"),muted(d,"Windows Credential Manager / Linux Secret Service. Ubuntu headless có thể dùng biến môi trường.")].spacing(12),false),
        panel(d,column![heading(d,"Chính sách dữ liệu"),body(d,if a.cloud_consent{"Đã đồng ý Cloud API cho phiên hiện tại"}else{"Chưa đồng ý Cloud API cho phiên hiện tại"}),body(d,"PDF worker riêng; giới hạn 256 MiB / 5.000 trang; lease SQLite chống ghi đè."),muted(d,"BOOK_MIN_AVAILABLE_MIB kiểm tra RAM khả dụng trước khi nhận việc; không phải hard limit. Linux service có cgroup limits. Windows chưa có Job Object. Không mở PDF không tin cậy ngoài môi trường cô lập.")].spacing(12),false),
        panel(d,column![heading(d,"Quality Gate"),status(d,"Chưa xác minh kết quả audit / build trên máy này",Tone::Warning),code(d,"cargo test --workspace --locked\ncargo audit\ncargo deny check\ngitleaks git --redact"),muted(d,"Xem SECURITY.md và security/SECURITY-REPORT.md. Phải chạy trên bản Cargo.lock thực tế trước phát hành.")].spacing(12),false)
    ].spacing(u32::from(d.gap())).into()
}
fn job_label(j: &Job) -> (&'static str, Tone) {
    match j.state.as_str() {
        "queued" => ("Đang chờ", Tone::Neutral),
        "running" if j.control == "pause" => ("Đã yêu cầu tạm dừng", Tone::Warning),
        "running" if j.control == "cancel" => ("Đã yêu cầu hủy", Tone::Warning),
        "running" => ("Running (trạng thái lưu)", Tone::Neutral),
        "paused" => ("Tạm dừng", Tone::Warning),
        "failed" => ("Lỗi · cần tiếp tục", Tone::Error),
        "limited" => ("Đã hết ngân sách job", Tone::Warning),
        "cancelled" => ("Đã hủy job", Tone::Neutral),
        "completed" => ("Đã xuất PDF", Tone::Success),
        _ => ("Không rõ", Tone::Warning),
    }
}
fn jobs<'a>(a: &'a App, av: &Available) -> Element<'a, Message> {
    let d = a.design;
    let matching = super::queue_spec(a).ok();
    let same = |j: &Job| {
        matching.as_ref().is_some_and(|s| {
            s.engine == j.spec.engine
                && s.model == j.spec.model
                && s.local_url == j.spec.local_url
                && (!j.spec.remote_consent || s.remote_consent)
        })
    };
    let start = av.idle
        && matching.is_some()
        && a.jobs
            .iter()
            .any(|j| j.state == "running" || (j.state == "queued" && same(j)));
    let has_pending = a
        .jobs
        .iter()
        .any(|j| matches!(j.state.as_str(), "queued" | "running"));
    let mut col=column![title(d,"Hàng đợi dịch"),muted(d,"SQLite bền vững · một scheduler mỗi thư viện · Alt+8"),
      row![metric(d,"Chờ xử lý",a.jobs.iter().filter(|j|j.state=="queued").count().to_string()),metric(d,"Tạm dừng / lỗi",a.jobs.iter().filter(|j|matches!(j.state.as_str(),"paused"|"failed")).count().to_string()),metric(d,"Đã xuất PDF (job)",a.jobs.iter().filter(|j|j.state=="completed").count().to_string())].spacing(8),
      panel(d,column![heading(d,"Điều phối"),body(d,format!("Cấu hình phiên chạy: {} · {}",a.engine.engine,a.engine.model)),muted(d,"Khởi chạy chỉ nhận các job khớp provider/model/URL hiện tại. Cần xác nhận cloud hoặc Ollama từ xa lại sau khi mở ứng dụng."),
        row![action(d,"Chạy / khôi phục hàng đợi",start.then_some(Message::StartQueue),true,false),action(d,"Tạm dừng tất cả",(!a.busy&&has_pending).then_some(Message::StopTranslation),false,false)].spacing(8).wrap(),
        row![action(d,"Cấu hình AI",Some(Message::Navigate(Page::Engine)),false,false),action(d,"Thêm sách",Some(Message::Navigate(Page::Setup)),false,false)].spacing(8),
        muted(d,"Đưa về hàng đợi (Resume) chuyển job sang trạng thái chờ; nếu runner đã dừng, nhấn Chạy / khôi phục. Hủy job không xóa bản dịch. Khi hết ngân sách, tạo job mới từ checkpoint.")].spacing(10),true)
    ].spacing(u32::from(d.gap()));
    if let Some(err) = &a.queue_error {
        col = col.push(status(
            d,
            format!("Không đọc được scheduler: {err}"),
            Tone::Error,
        ));
    }
    if a.jobs.is_empty() {
        col = col.push(panel(
            d,
            body(
                d,
                if a.queue_loading {
                    "Đang đọc hàng đợi…"
                } else {
                    "Chưa có công việc. Chọn sách và thêm job từ Thư viện hoặc Cấu hình AI."
                },
            ),
            false,
        ));
    }
    for j in a.jobs.iter().skip(a.queue_page * 20).take(20) {
        let (phase, tone) = job_label(j);
        let p = a
            .catalog
            .items
            .iter()
            .find(|e| e.key == j.book_key)
            .and_then(|e| e.progress.as_ref().ok());
        let budget = |n: Option<i64>| n.map(|n| n.to_string()).unwrap_or_else(|| "∞".into());
        let mut info = column![
            row![
                body(d, format!("#{}  {}", j.id, j.book_key)).width(Length::Fill),
                status(d, phase, tone)
            ]
            .spacing(8)
            .align_y(iced::Alignment::Center),
            muted(
                d,
                format!(
                    "{} · {}{}",
                    j.spec.engine,
                    j.spec.model,
                    if same(j) {
                        ""
                    } else {
                        " · khác cấu hình phiên"
                    }
                )
            ),
            muted(
                d,
                format!(
                    "Lượt nhận khối: {} / {} · HTTP attempts: {} / {}",
                    j.chunks_started,
                    budget(j.spec.max_chunks),
                    j.requests_started,
                    budget(j.spec.max_requests)
                )
            )
        ]
        .spacing(8);
        if j.usage.reported_responses > 0 {
            info=info.push(muted(d,format!("Token quan sát: input {} (+{} bổ sung), output {} (+{} bổ sung) · {}/{} lượt HTTP có dữ liệu",j.usage.input_tokens,j.usage.additional_input_tokens,j.usage.output_tokens,j.usage.additional_output_tokens,j.usage.reported_responses,j.requests_started)));
        } else {
            info = info.push(muted(
                d,
                "Chưa có dữ liệu token từ provider; không đồng nghĩa chi phí bằng 0.",
            ));
        }
        if let Some(p) = p {
            let pct = if p.total == 0 {
                0.0
            } else {
                100.0 * p.completed as f32 / p.total as f32
            };
            info = info
                .push(progress_bar(0.0..=100.0, pct.clamp(0.0, 100.0)).girth(12.0))
                .push(muted(
                    d,
                    format!(
                        "{:.1}% · {}/{} khối đã lưu · {}",
                        pct,
                        p.completed,
                        p.total,
                        if p.pdf_ready {
                            "PDF sẵn sàng"
                        } else {
                            "Chưa xuất PDF"
                        }
                    ),
                ));
        }
        if !j.detail.is_empty() {
            info = info.push(muted(d, &j.detail));
        }
        if av.idle && matches!(j.state.as_str(), "queued" | "paused" | "failed" | "running") {
            info = info.push(action(
                d,
                "Dùng cấu hình job",
                Some(Message::UseJobSettings(j.id)),
                false,
                false,
            ));
        }
        let pause =
            !a.busy && (j.state == "queued" || (j.state == "running" && j.control.is_empty()));
        let resume = !a.busy && matches!(j.state.as_str(), "paused" | "failed");
        let cancel = !a.busy
            && matches!(j.state.as_str(), "queued" | "running" | "paused" | "failed")
            && j.control != "cancel";
        if pause || resume || cancel {
            info = info.push(
                row![
                    action(
                        d,
                        "Tạm dừng",
                        pause.then_some(Message::QueueControl(j.id, Control::Pause)),
                        false,
                        false
                    ),
                    action(
                        d,
                        "Đưa về hàng đợi",
                        resume.then_some(Message::QueueControl(j.id, Control::Resume)),
                        true,
                        false
                    ),
                    action(
                        d,
                        "Hủy job",
                        cancel.then_some(Message::QueueControl(j.id, Control::Cancel)),
                        false,
                        true
                    )
                ]
                .spacing(8)
                .wrap(),
            );
        }
        col = col.push(panel(d, info, false));
    }
    let pages = (a.jobs.len().saturating_sub(1) / 20) + 1;
    col.push(
        row![
            action(
                d,
                "Trang trước",
                (a.queue_page > 0).then_some(Message::QueuePage(a.queue_page.saturating_sub(1))),
                false,
                false
            ),
            body(
                d,
                format!(
                    "Trang {} / {} · tối đa 1200 job gần đây/đang hoạt động",
                    a.queue_page + 1,
                    pages
                )
            ),
            action(
                d,
                "Trang sau",
                (a.queue_page + 1 < pages).then_some(Message::QueuePage(a.queue_page + 1)),
                false,
                false
            )
        ]
        .spacing(8)
        .align_y(iced::Alignment::Center),
    )
    .into()
}
pub fn view(a: &App) -> Element<'_, Message> {
    let d = a.design;
    let u = pro::ui();
    let av = Available::new(a);
    let mut nav = column![
        heading(d, "Book Translator"),
        muted(d, format!("DESKTOP / v{}", env!("CARGO_PKG_VERSION"))),
        Space::new().height(12)
    ]
    .spacing(6);
    for (i, (page, label)) in PAGES.iter().copied().enumerate() {
        let selected = a.page == page;
        nav = nav.push(
            button(
                row![
                    body(d, label).width(Length::Fill),
                    body(d, format!("Alt+{}", i + 1)).size(u32::from(u.small_size))
                ]
                .align_y(iced::Alignment::Center)
                .spacing(6),
            )
            .width(Length::Fill)
            .height(u.button_height as f32)
            .padding([8, 10])
            .style(move |_, s| {
                let mut style = d.button(selected, false, s);
                if selected {
                    style = d.button(true, false, s);
                }
                style
            })
            .on_press(Message::Navigate(page)),
        );
    }
    nav = nav
        .push(Space::new().height(16))
        .push(muted(d, "Phiên dịch giữ checkpoint"))
        .push(muted(d, "Ctrl+K: lệnh bàn phím"));
    let sidebar = container(scrollable(nav).height(Length::Fill))
        .width(u.sidebar_width as f32)
        .height(Length::Fill)
        .padding(16)
        .style(move |_| d.panel(false));
    let page = match a.page {
        Page::Dashboard => dashboard(a, &av),
        Page::Setup => library(a, &av),
        Page::Engine => ai_engine(a, &av),
        Page::Connection => connection(a, &av),
        Page::Appearance => appearance(a),
        Page::Help => help(a),
        Page::Security => security(a),
        Page::Jobs => jobs(a, &av),
        Page::Workspace => super::workspace::view(a),
    };
    let command = column![
        muted(d, "Lệnh bàn phím (Ctrl+K) — nhập help để xem các lệnh"),
        row![
            text_input("Ví dụ: refresh hoặc ai ollama", &a.command)
                .id(COMMAND_ID)
                .font(d.body())
                .size(u32::from(u.body_size))
                .padding(u.input_padding)
                .on_input(Message::CommandInput)
                .on_submit(Message::RunCommand)
                .style(move |_, s| d.input(s)),
            action(
                d,
                "Thực hiện",
                (!a.command.trim().is_empty()).then_some(Message::RunCommand),
                false,
                false
            )
        ]
        .spacing(8)
    ]
    .spacing(4);
    let notice = if a.error {
        Tone::Error
    } else if a.busy {
        Tone::Warning
    } else {
        Tone::Neutral
    };
    let banner = panel(
        d,
        column![
            status(
                d,
                if a.error {
                    "Lỗi"
                } else if a.busy {
                    "Đang xử lý"
                } else {
                    "Thông báo hệ thống"
                },
                notice
            ),
            body(d, &a.notice).size(14)
        ]
        .spacing(6),
        false,
    );
    let content = column![
        command,
        scrollable(
            container(column![banner, page].spacing(16))
                .width(Length::Fill)
                .padding([8, 4])
        )
        .spacing(8)
        .id(SCROLL_ID)
        .height(Length::Fill)
    ]
    .spacing(12);
    container(
        row![
            sidebar,
            container(content)
                .padding(u.page_padding)
                .width(Length::Fill)
                .height(Length::Fill)
        ]
        .spacing(0),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .style(move |_| container::Style {
        background: Some(d.background().into()),
        text_color: Some(d.ink()),
        ..Default::default()
    })
    .into()
}
