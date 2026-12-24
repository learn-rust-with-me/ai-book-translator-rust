use super::shell::mix;
use super::*;
use crate::catalog::Sort;
use iced::widget::column;
use iced::widget::{stack, Row};
use iced::Alignment;

pub(crate) fn cover<'a>(a: &App, e: &Entry, w: f32, h: f32) -> Element<'a, Message> {
    let d = a.visual();
    if let Some(path) = &e.cover {
        return image(image::Handle::from_path(path.clone()))
            .width(w)
            .height(h)
            .content_fit(ContentFit::Contain)
            .into();
    }
    let mut label = column![symbol(a, Icon::Pdf, false)]
        .align_x(Alignment::Center)
        .spacing(8);
    if w > 70. {
        let text = if a.catalog.cover_errors.contains_key(&e.key) {
            "Không có bìa"
        } else if e.progress.is_err() {
            "Lỗi dữ liệu"
        } else {
            "Chờ tạo bìa"
        };
        label = label.push(muted(d, text).size(13));
    }
    container(label)
        .center_x(w)
        .center_y(h)
        .style(move |_| fill(mix(d.background(), d.ink(), 0.06), 6.))
        .into()
}

fn job<'a>(a: &'a App, e: &Entry) -> Option<&'a Job> {
    a.jobs
        .iter()
        .find(|j| queue::matches(j, e) && queue::current(j))
}

fn state(a: &App, e: &Entry) -> (&'static str, Tone, Icon) {
    let Ok(p) = &e.progress else {
        return ("Lỗi dữ liệu", Tone::Error, Icon::Close);
    };
    if let Some(j) = job(a, e) {
        let (label, tone) = job_label(j);
        return match j.state.as_str() {
            "running"
                if a.worker.is_some()
                    && j.control.is_empty()
                    && crate::queue_spec(a).is_ok_and(|spec| queue::compatible(&spec, j)) =>
            {
                ("Đang dịch", Tone::Success, Icon::Wave)
            }
            "paused" => (label, tone, Icon::Pause),
            "failed" => ("Cần thử lại", Tone::Error, Icon::Wait),
            _ => (label, tone, Icon::Wait),
        };
    }
    if p.pdf_ready {
        ("Đã xuất PDF", Tone::Success, Icon::Done)
    } else if p.total > 0 && p.remaining == 0 {
        ("Chờ xuất PDF", Tone::Warning, Icon::Pdf)
    } else if p.completed > 0 {
        ("Đã dịch một phần", Tone::Neutral, Icon::Book)
    } else {
        ("Chưa dịch", Tone::Neutral, Icon::Book)
    }
}

fn phase<'a>(a: &App, e: &Entry) -> Element<'a, Message> {
    let d = a.visual();
    let (label, tone, icon) = state(a, e);
    let color = match tone {
        Tone::Warning => {
            if dark(d) {
                Color::from_rgb8(243, 182, 115)
            } else {
                pro::color(&pro::ui().warning)
            }
        }
        Tone::Error => {
            if dark(d) {
                Color::from_rgb8(242, 162, 152)
            } else {
                Color::from_rgb8(163, 57, 48)
            }
        }
        Tone::Neutral => subtle(d),
        Tone::Success => d.success(),
    };
    row![
        a.reader
            .icons
            .get(icon, usize::from(matches!(tone, Tone::Success)), 16.),
        body(d, label).size(13).color(color)
    ]
    .spacing(6)
    .align_y(Alignment::Center)
    .into()
}

fn percent(p: &crate::Progress) -> Option<f32> {
    // Whole percentages must not round a partial checkpoint up to 100%.
    (p.total > 0)
        .then(|| ((u128::from(p.completed.min(p.total)) * 100) / u128::from(p.total)) as f32)
}
pub(super) fn meter<'a>(
    d: Design,
    p: Option<&crate::Progress>,
    long: bool,
) -> Element<'a, Message> {
    let Some((p, n)) = p.and_then(|p| percent(p).map(|n| (p, n))) else {
        return muted(d, "Chưa có số liệu").into();
    };
    let label = if long { " khối đã lưu" } else { "" };
    column![
        row![
            body(d, format!("{} / {}{label}", p.completed, p.total))
                .size(13)
                .width(Length::Fill),
            body(d, format!("{n:.0}%"))
                .font(d.head())
                .color(d.primary())
                .size(14)
        ]
        .align_y(Alignment::Center),
        progress_bar(0.0..=100., n)
            .girth(pro::ui().progress_height as f32)
            .style(move |_| progress_bar::Style {
                background: d.ink().scale_alpha(0.13).into(),
                bar: d.primary().into(),
                border: iced::border::rounded(5)
            })
    ]
    .spacing(6)
    .width(Length::Fill)
    .into()
}

pub(crate) fn featured(a: &App) -> Option<&Entry> {
    let c = &a.catalog.items;
    a.jobs
        .iter()
        .filter(|j| j.state == "running")
        .find_map(|j| c.iter().find(|e| queue::matches(j, e)))
        .or_else(|| book_key(a).and_then(|k| c.iter().find(|e| e.key == k)))
        .or_else(|| {
            c.iter()
                .filter(|e| {
                    e.progress
                        .as_ref()
                        .is_ok_and(|p| p.completed > 0 && !p.pdf_ready)
                })
                .max_by_key(|e| e.added)
        })
        .or_else(|| c.iter().max_by_key(|e| e.added))
}

fn banner<'a>(a: &App, inside: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    let d = a.visual();
    let body = container(inside).width(Length::Fill).padding([21, 26]);
    if a.design == Design::Professional {
        stack![body].push_under(art::lake(dark(d))).into()
    } else {
        body.style(move |_| d.panel(false)).into()
    }
}

pub(super) fn waiting_for_pdf(e: &Entry) -> bool {
    e.progress
        .as_ref()
        .is_ok_and(|p| p.total > 0 && p.remaining == 0 && !p.pdf_ready)
}

pub(super) fn export_button<'a>(a: &'a App, e: &Entry, av: &Available) -> Element<'a, Message> {
    if book_key(a).as_ref() == Some(&e.key) {
        with_icon(
            a,
            Icon::Pdf,
            "Xuất PDF",
            av.build.then_some(Message::Build),
            false,
        )
    } else {
        with_icon(
            a,
            Icon::Pdf,
            "Mở để xuất",
            av.edit_book
                .then(|| Message::Interface(Event::Checkpoint(e.key.clone()))),
            false,
        )
    }
}

pub(super) fn hero<'a>(a: &'a App, e: &'a Entry) -> Element<'a, Message> {
    let d = a.visual();
    let w = (a.reader.content_width() * 0.37).clamp(272., 432.);
    let detail = Message::Interface(Event::Details(e.key.clone()));
    let job = job(a, e);
    let first = if let Some(control) = job.and_then(|j| queue::quick(a, j)) {
        control
    } else if e.progress.as_ref().is_ok_and(|p| p.pdf_ready) {
        with_icon(
            a,
            Icon::Book,
            "Mở bản dịch",
            Some(Message::OpenBook(e.key.clone(), true)),
            false,
        )
    } else if waiting_for_pdf(e) {
        export_button(a, e, &Available::new(a))
    } else if job.is_some() {
        with_icon(
            a,
            Icon::Queue,
            "Hàng đợi",
            Some(Message::Navigate(Page::Jobs)),
            false,
        )
    } else {
        with_icon(
            a,
            Icon::Edit,
            "Hiệu đính",
            e.progress
                .is_ok()
                .then(|| Message::Workspace(crate::workspace::Message::Open(e.key.clone()))),
            false,
        )
    };
    let extra = job
        .map(|j| format!("   ·   {}", short(&j.spec.engine, 14)))
        .unwrap_or_default();
    let size = if e.title.chars().count() > 20 { 23 } else { 31 };
    let info = column![
        phase(a, e),
        body(d, short(&e.title, (w / 13.) as usize))
            .font(reading_font())
            .size(size)
            .wrapping(text::Wrapping::Glyph),
        row![
            muted(d, "Tiếng Anh").size(13),
            a.reader.icons.get(Icon::Arrow, 0, 15.),
            muted(d, format!("Tiếng Việt{extra}")).size(13)
        ]
        .spacing(6)
        .align_y(Alignment::Center),
        meter(d, e.progress.as_ref().ok(), true),
        row![
            first,
            button(
                row![body(d, "Chi tiết").size(14), symbol(a, Icon::Right, false)]
                    .align_y(Alignment::Center)
                    .spacing(4)
            )
            .padding(10)
            .style(move |_, s| flat(d, false, s))
            .on_press(detail)
        ]
        .spacing(8)
        .align_y(Alignment::Center)
    ]
    .spacing(8)
    .width(w);
    banner(
        a,
        row![cover(a, e, 112., 166.), info]
            .spacing(24)
            .align_y(Alignment::Center),
    )
}

fn tile<'a>(
    a: &'a App,
    e: &'a Entry,
    index: usize,
    width: f32,
    list: bool,
) -> Element<'a, Message> {
    let d = a.visual();
    let selected = a.catalog.selected.contains(&e.key);
    let picking = a.reader.picking || !a.catalog.selected.is_empty();
    let detail = Message::Interface(Event::Details(e.key.clone()));
    let press = if picking {
        Message::SelectCatalog(e.key.clone(), !selected)
    } else {
        detail.clone()
    };
    let shade = [
        0x405693, 0xe99251, 0xcd9d7d, 0x298d9f, 0x8a69c8, 0x768e49, 0xdf5647, 0x2b735e,
    ][index % 8];
    let bg = mix(
        d.background(),
        iced_design_framework::runtime_design::rgb(shade),
        if dark(d) { 0.16 } else { 0.105 },
    );
    let title = button(
        body(
            d,
            short(
                &e.title,
                if list {
                    42
                } else {
                    ((width - 35.) / 8.5) as usize
                },
            ),
        )
        .size(15)
        .font(d.head())
        .color(d.ink()),
    )
    .padding(0)
    .style(move |_, s| flat(d, false, s))
    .on_press(detail.clone());
    let more = tool(a, Icon::More, "Thông tin và thao tác", detail, false);
    let mut pick = checkbox(selected);
    if picking {
        pick = pick.on_toggle(move |v| Message::SelectCatalog(e.key.clone(), v))
    }
    if list {
        let mut line = row![].align_y(Alignment::Center).spacing(15);
        if picking {
            line = line.push(pick);
        }
        return line
            .push(
                button(cover(a, e, 46., 66.))
                    .style(move |_, s| flat(d, selected, s))
                    .on_press(press),
            )
            .push(column![title, phase(a, e)].width(Length::Fill).spacing(7))
            .push(container(meter(d, e.progress.as_ref().ok(), true)).width(244))
            .push(more)
            .into();
    }
    let u = pro::ui();
    let art = container(cover(
        a,
        e,
        f32::from(u.library_cover_width),
        f32::from(u.library_cover_height),
    ))
    .center_x(Length::Fill)
    .center_y(f32::from(u.library_cover_area));
    let mut face = stack![button(art)
        .padding(0)
        .width(Length::Fill)
        .style(move |_, s| {
            let active = selected || matches!(s, button::Status::Hovered | button::Status::Pressed);
            button::Style {
                background: Some(if selected { tint(d) } else { bg }.into()),
                border: Border {
                    color: d.primary(),
                    width: if active { 2. } else { 0. },
                    radius: 11.into(),
                },
                ..Default::default()
            }
        })
        .on_press(press)];
    if picking {
        face = face.push(container(pick).padding(9));
    }
    let mut footer = row![container(phase(a, e)).width(Length::Fill)].align_y(Alignment::Center);
    if let Some(pct) = e
        .progress
        .as_ref()
        .ok()
        .filter(|p| !p.pdf_ready)
        .and_then(percent)
    {
        footer = footer.push(muted(d, format!("{pct:.0}%")).size(13));
    }
    column![
        face,
        row![container(title).width(Length::Fill), more].align_y(Alignment::Center),
        footer
    ]
    .spacing(3)
    .width(width)
    .into()
}

pub(super) fn details<'a>(a: &'a App, e: &'a Entry, av: &Available) -> Element<'a, Message> {
    let d = a.visual();
    let selected = a.catalog.selected.contains(&e.key);
    let mut details = column![
        row![
            cover(a, e, 84., 122.),
            column![
                heading(d, &e.title),
                phase(a, e),
                muted(d, &e.key).wrapping(text::Wrapping::Glyph)
            ]
            .spacing(8)
            .width(Length::Fill)
        ]
        .spacing(16)
        .align_y(Alignment::Center),
        meter(d, e.progress.as_ref().ok(), true)
    ]
    .spacing(10);
    if let Err(err) = &e.progress {
        details = details.push(muted(d, format!("Lỗi checkpoint · {err}")));
    }
    if let Some(j) = job(a, e) {
        details = details.push(muted(
            d,
            format!("Tác vụ #{} · {} · {}", j.id, j.spec.engine, j.spec.model),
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
    let can_export = waiting_for_pdf(e);
    let select = action(
        d,
        if selected {
            "Bỏ chọn"
        } else {
            "Chọn để dịch"
        },
        (selected
            || e.progress
                .as_ref()
                .is_ok_and(|p| p.total > 0 && !p.pdf_ready))
        .then(|| Message::SelectCatalog(e.key.clone(), !selected)),
        false,
        false,
    );
    let checkpoint = action(
        d,
        if can_export {
            "Mở để xuất PDF"
        } else {
            "Xem tổng quan"
        },
        (av.edit_book && a.books.contains(&e.key))
            .then(|| Message::Interface(Event::Checkpoint(e.key.clone()))),
        false,
        false,
    );
    let editor = action(
        d,
        "Hiệu đính",
        e.progress
            .is_ok()
            .then(|| Message::Workspace(crate::workspace::Message::Open(e.key.clone()))),
        true,
        false,
    );
    details
        .push(
            row![
                action(
                    d,
                    "Mở bản gốc",
                    e.pdf(false)
                        .is_file()
                        .then(|| Message::OpenBook(e.key.clone(), false)),
                    false,
                    false
                ),
                action(
                    d,
                    "Mở bản dịch",
                    ready.then(|| Message::OpenBook(e.key.clone(), true)),
                    false,
                    false
                )
            ]
            .spacing(8)
            .wrap(),
        )
        .push(row![editor, checkpoint, select].spacing(8).wrap())
        .into()
}

fn columns(width: f32) -> usize {
    let gap = f32::from(pro::ui().library_grid_gap);
    (((width + gap) / (f32::from(pro::ui().library_card_width) + gap)).floor() as usize).clamp(3, 6)
}
pub(super) fn view<'a>(a: &'a App, av: &Available) -> Element<'a, Message> {
    let d = a.visual();
    let c = &a.catalog;
    let page = c.page_view();
    let mut content = column![row![
        title(d, "Thư viện sách").width(Length::Fill),
        container(
            row![
                symbol(a, Icon::Search, false),
                text_input("Tìm tên sách", &c.query)
                    .width(190)
                    .font(d.body())
                    .padding(12)
                    .size(15)
                    .on_input(Message::CatalogQuery)
                    .style(move |_, s| {
                        let mut style = d.input(s);
                        style.background = Color::TRANSPARENT.into();
                        if !matches!(s, text_input::Status::Focused { .. }) {
                            style.border = Border::default();
                        }
                        style
                    })
            ]
            .align_y(Alignment::Center)
            .spacing(3)
        )
        .padding([0, 12])
        .style(move |_| d.panel(false)),
        with_icon(
            a,
            Icon::Plus,
            "Thêm PDF",
            av.edit_book.then_some(Message::PickMany),
            true
        )
    ]
    .spacing(12)
    .align_y(Alignment::Center)]
    .spacing(20);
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

    if let Some(e) = featured(a) {
        content = content.push(hero(a, e));
    } else if c.loading() {
        // Keep the first frame light and reserve the space for the featured book.
        content = content.push(
            container(
                row![
                    symbol(a, Icon::Books, true),
                    heading(d, "Đang mở thư viện…")
                ]
                .spacing(12)
                .align_y(Alignment::Center),
            )
            .padding([0, 26])
            .width(Length::Fill)
            .center_y(f32::from(pro::ui().library_cover_area))
            .style(move |_| d.panel(false)),
        );
    } else if c.scan_error.is_none() {
        let prompt = if c.importing {
            "Đang thêm sách…"
        } else {
            "Thêm cuốn sách đầu tiên"
        };
        content = content.push(banner(a,column![
            heading(d,prompt).size(24),
            body(d,"Chọn một hoặc nhiều tệp PDF tiếng Anh. Mỗi cuốn có một bản dịch và tiến độ riêng.").size(15),
            with_icon(a,Icon::Upload,"Chọn tệp PDF",av.edit_book.then_some(Message::PickMany),true)
        ].width(360).spacing(16)));
    }
    let picking = a.reader.picking || !c.selected.is_empty();
    let list = a.reader.prefs.list;
    let mut tabs = Row::new().spacing(4).align_y(Alignment::Center);
    for filter in Filter::ALL {
        if filter == Filter::Error
            && c.filter != filter
            && !c.items.iter().any(|e| e.progress.is_err())
        {
            continue;
        }
        let active = c.filter == filter;
        let mut label = row![body(d, filter.to_string())
            .size(14)
            .color(if active { d.primary() } else { subtle(d) })
            .font(if active { d.head() } else { d.body() })]
        .align_y(Alignment::Center)
        .spacing(7);
        if active {
            label = label.push(
                container(
                    body(d, page.matches.to_string())
                        .size(12)
                        .color(d.primary()),
                )
                .padding([2, 6])
                .style(move |_| fill(tint(d), 9.)),
            );
        }
        let width = match filter {
            Filter::All => 62.,
            Filter::Pending => 92.,
            Filter::Complete => 106.,
            Filter::Error => 44.,
        } + if active { 40. } else { 0. };
        let underline = container(Space::new())
            .width(width)
            .height(2)
            .style(move |_| {
                fill(
                    if active {
                        d.primary()
                    } else {
                        Color::TRANSPARENT
                    },
                    1.,
                )
            });
        tabs = tabs.push(
            button(column![
                container(label).center_x(width).center_y(40),
                underline
            ])
            .padding(0)
            .style(move |_, s| flat(d, false, s))
            .on_press(Message::CatalogFilter(filter)),
        );
    }
    let switch = |list| {
        Message::Interface(Event::Appearance(pro::Appearance {
            list,
            ..a.reader.prefs
        }))
    };
    let tools = row![
        button(
            row![symbol(a, Icon::Done, picking), body(d, "Chọn").size(14)]
                .spacing(5)
                .align_y(Alignment::Center)
        )
        .padding([8, 8])
        .style(move |_, s| flat(d, picking, s))
        .on_press(Message::Interface(Event::Batch)),
        symbol(a, Icon::Sort, false),
        pick_list(Sort::OPTIONS, Some(c.sort), |s| Message::Interface(
            Event::Sort(s)
        ))
        .text_size(14)
        .padding([9, 8])
        .style(move |_, s| pick_list::Style {
            text_color: d.ink(),
            handle_color: subtle(d),
            placeholder_color: subtle(d),
            background: if s == pick_list::Status::Active {
                Color::TRANSPARENT
            } else {
                tint(d)
            }
            .into(),
            border: iced::border::rounded(8),
        }),
        tool(a, Icon::Grid, "Dạng lưới", switch(false), !list),
        tool(a, Icon::Lines, "Dạng danh sách", switch(true), list)
    ]
    .align_y(Alignment::Center)
    .spacing(4);
    if !c.items.is_empty() {
        content = content.push(column![
            row![tabs, Space::new().width(Length::Fill), tools].align_y(Alignment::Center),
            iced::widget::rule::horizontal(1)
        ]);
    }
    if picking {
        content = content.push(
            row![
                body(
                    d,
                    format!(
                        "Đã chọn {} sách · {} đủ điều kiện",
                        c.selected.len(),
                        c.ready_selection().count()
                    )
                )
                .width(Length::Fill),
                action(
                    d,
                    "Chọn tất cả theo lọc",
                    (page.matches > 0).then_some(Message::SelectAllCatalog),
                    false,
                    false
                ),
                action(
                    d,
                    "Hủy chọn",
                    Some(Message::Interface(Event::Batch)),
                    false,
                    false
                )
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        );
        if a.worker.is_some() {
            content = content.push(action(
                d,
                "Xem hàng đợi đang chạy",
                Some(Message::Navigate(Page::Jobs)),
                true,
                false,
            ));
        } else if a.engine.engine == Engine::Workspace {
            content = content.push(panel(d,column![
                heading(d,"ChatGPT Workspace (MCP)"),
                muted(d,"Sao chép danh sách cho Agent. MCP vẫn có thể thấy các sách đã đăng ký. Bạn cần tự khởi chạy Agent."),
                action(d,"Sao chép danh sách cho Agent",(!c.selected.is_empty()).then_some(Message::CopySelected),true,false)
            ].spacing(8),false));
        } else {
            let limit = if a.engine.max_chunks.trim().is_empty() {
                "Dịch lần lượt từng sách và tự xuất PDF khi đủ nội dung. Áp dụng giới hạn HTTP nếu đã đặt.".to_owned()
            } else {
                format!("Mỗi tác vụ được nhận tối đa {} khối, tính cả lần lỗi hoặc gián đoạn. Kiểm tra giới hạn HTTP trong Cấu hình AI.",a.engine.max_chunks)
            };
            content = content.push(panel(
                d,
                column![
                    heading(
                        d,
                        format!("Dịch bằng {} · {}", a.engine.engine, a.engine.model)
                    ),
                    muted(d, limit),
                    row![
                        action(
                            d,
                            "Dịch các sách đã chọn",
                            av.batch_worker.then_some(Message::StartSelected),
                            true,
                            false
                        ),
                        action(
                            d,
                            "Cấu hình AI",
                            Some(Message::Navigate(Page::Engine)),
                            false,
                            false
                        )
                    ]
                    .spacing(8)
                ]
                .spacing(8),
                false,
            ));
        }
    }
    let visible = page.entries;
    if visible.is_empty() && !c.items.is_empty() {
        content = content.push(muted(
            d,
            "Không tìm thấy sách. Thử tên khác hoặc đổi bộ lọc.",
        ));
    }
    let gap = f32::from(pro::ui().library_grid_gap);
    let width = a.reader.content_width();
    let count = if list { 1 } else { columns(width) };
    let w = (width - (count - 1) as f32 * gap) / count as f32;
    for (r, entries) in visible.chunks(count).enumerate() {
        let mut line = Row::new().spacing(gap);
        for (i, e) in entries.iter().enumerate() {
            line = line.push(tile(a, e, r * count + i, w, list));
        }
        content = content.push(line.width(Length::Fill));
        if list {
            content = content.push(iced::widget::rule::horizontal(1));
        }
    }
    let pages = page.pages;
    if pages > 1 {
        content = content.push(
            row![
                action(
                    d,
                    "Trang trước",
                    (c.page > 0).then_some(Message::CatalogPage(c.page.saturating_sub(1))),
                    false,
                    false
                ),
                body(d, format!("{} / {pages}", c.page + 1)),
                action(
                    d,
                    "Trang sau",
                    (c.page + 1 < pages).then_some(Message::CatalogPage(c.page + 1)),
                    false,
                    false
                )
            ]
            .spacing(12)
            .align_y(Alignment::Center),
        );
    }
    if !c.cover_errors.is_empty() {
        content = content.push(
            row![
                muted(d, "Không tạo được một số bìa. Kiểm tra PDFium.").width(Length::Fill),
                action(
                    d,
                    "Thử lại bìa",
                    (!c.cover_busy).then_some(Message::RetryCovers),
                    false,
                    false
                )
            ]
            .align_y(Alignment::Center),
        );
    }
    content = content.push(
        row![
            with_icon(
                a,
                if a.reader.advanced {
                    Icon::Down
                } else {
                    Icon::Right
                },
                "Cấu hình nâng cao",
                Some(Message::Interface(Event::Advanced)),
                false
            ),
            action(
                d,
                "Làm mới · F5",
                av.refresh.then_some(Message::Refresh),
                false,
                false
            )
        ]
        .spacing(8),
    );
    if a.reader.advanced {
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

        content = content
            .push(muted(
                d,
                format!(
                    "QA · {} khối đã kiểm tra · {} cần hiệu đính · {} tái sử dụng",
                    qa.0, qa.1, qa.2
                ),
            ))
            .push(muted(
                d,
                if std::env::var_os("BOOK_OCR_EXECUTABLE").is_some() {
                    "OCR cục bộ đã cấu hình, chưa xác minh."
                } else {
                    "Chưa đặt BOOK_OCR_EXECUTABLE cho sách scan."
                },
            ));
        content = content.push(panel(d,column![
            heading(d,"Checkpoint và cấu hình nâng cao"),
            muted(d,format!("Thư viện · {}",crate::library_parent(a).display())),
            path_field(d,"Phông chữ xuất PDF","Chọn tệp TTF hỗ trợ tiếng Việt cho các sách mới.",&a.font,Field::Font,av.edit_book,true),
            path_field(d,"Thư mục checkpoint đang chọn","Thư viện là thư mục cha của checkpoint. Chọn checkpoint cũ hoặc đường dẫn sách mới.",&a.work,Field::Work,av.edit_book,true),
            path_field(d,"PDF nguồn","Dùng khi đăng ký từng sách theo đường dẫn. Thư mục checkpoint mới phải chưa tồn tại.",&a.source,Field::Source,av.edit_book,true),
            action(d,"Đăng ký một sách",av.register.then_some(Message::Init),false,false),
            path_field(d,"Tệp thực thi của backend Rust","Biên dịch toàn bộ Cargo workspace trước khi chạy.",&a.backend,Field::Backend,av.idle,true),
            action(d,"Lưu cấu hình",Some(Message::SaveConfig),false,false)
        ].spacing(12),false));
    }
    content.into()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn responsive_shelf_and_unknown_progress() {
        assert_eq!(columns(760.), 3);
        assert_eq!(columns(1000.), 4);
        assert_eq!(columns(1700.), 6);
        assert_eq!(percent(&crate::Progress::default()), None);
        assert_eq!(
            percent(&crate::Progress {
                completed: 999,
                total: 1000,
                remaining: 1,
                ..Default::default()
            }),
            Some(99.)
        );
        assert_eq!(
            percent(&crate::Progress {
                completed: 3,
                total: 4,
                ..Default::default()
            }),
            Some(75.)
        );
        assert_eq!(short("Sách tiếng Việt", 4), "Sách…");
    }
}
