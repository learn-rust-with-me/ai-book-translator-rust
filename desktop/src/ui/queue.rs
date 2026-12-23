use super::*;
use iced::widget::column;
use iced::Alignment;

pub(super) fn matches(j: &Job, e: &Entry) -> bool {
    j.book_key == e.key && e.book_id.as_deref() == Some(j.book_id.as_str())
}
pub(super) fn compatible(s: &task_scheduler::Spec, j: &Job) -> bool {
    (!j.spec.cloud_consent || s.cloud_consent)
        && s.engine == j.spec.engine
        && s.model == j.spec.model
        && s.local_url == j.spec.local_url
        && (!j.spec.remote_consent || s.remote_consent)
}
pub(super) fn current(j: &Job) -> bool {
    matches!(j.state.as_str(), "running" | "queued" | "paused" | "failed")
}
pub(super) fn quick<'a>(a: &App, j: &Job) -> Option<Element<'a, Message>> {
    let (label, icon, control) = match j.state.as_str() {
        "running" if !j.control.is_empty() => return None,
        "running" | "queued" => ("Tạm dừng", Icon::Pause, Control::Pause),
        "paused" | "failed" => ("Xếp lại", Icon::Play, Control::Resume),
        _ => return None,
    };
    Some(with_icon(
        a,
        icon,
        label,
        (!a.busy).then_some(Message::QueueControl(j.id, control)),
        false,
    ))
}

pub(super) fn line<'a>(a: &'a App, j: &'a Job) -> Element<'a, Message> {
    let d = a.visual();
    let entry = a.catalog.items.iter().find(|e| matches(j, e));
    let name = entry.map_or(j.book_key.as_str(), |e| e.title.as_str());
    let (label, tone) = job_label(j);
    let info = column![
        body(d, short(name, 32)).font(d.head()).size(16),
        muted(
            d,
            format!(
                "#{} · {} · {}",
                j.id,
                j.spec.engine,
                short(&j.spec.model, 22)
            )
        )
        .size(13)
    ]
    .spacing(6)
    .width(Length::Fill);
    let mut line = row![].spacing(14).align_y(Alignment::Center);
    if let Some(e) = entry {
        line = line.push(library::cover(a, e, 44., 64.));
    }
    line = line
        .push(info)
        .push(
            container(library::meter(
                d,
                entry.and_then(|e| e.progress.as_ref().ok()),
                false,
            ))
            .width(142),
        )
        .push(container(status(d, label, tone)).width(146));
    if current(j) {
        let control = quick(a, j).unwrap_or_else(|| Space::new().into());
        line = line.push(container(control).align_right(120));
    }
    if a.page == Page::Dashboard {
        return line
            .push(tool(
                a,
                Icon::Right,
                "Mở hàng đợi",
                Message::Navigate(Page::Jobs),
                false,
            ))
            .into();
    }
    line.push(tool(
        a,
        if a.reader.job == Some(j.id) {
            Icon::Down
        } else {
            Icon::More
        },
        "Chi tiết tác vụ",
        Message::Interface(Event::Job(j.id)),
        a.reader.job == Some(j.id),
    ))
    .into()
}

fn details<'a>(a: &App, j: &Job, same: bool, av: &Available) -> Element<'a, Message> {
    let d = a.visual();
    let budget = |n: Option<i64>| n.map(|n| n.to_string()).unwrap_or_else(|| "∞".into());
    let mut info = column![
        muted(
            d,
            format!(
                "{} · {} · {}{}",
                j.book_key,
                j.spec.engine,
                j.spec.model,
                if same {
                    ""
                } else {
                    " · Khác cấu hình phiên"
                }
            )
        ),
        body(
            d,
            format!(
                "Lượt nhận khối  {} / {}      ·      Lượt gọi HTTP  {} / {}",
                j.chunks_started,
                budget(j.spec.max_chunks),
                j.requests_started,
                budget(j.spec.max_requests)
            )
        )
        .size(14)
    ]
    .spacing(10);
    if j.usage.reported_responses > 0 {
        let u = &j.usage;
        info = info.push(muted(d,format!(
            "Token đầu vào {} (+{} bổ sung) · đầu ra {} (+{} bổ sung) · có số liệu cho {}/{} lượt HTTP",
            u.input_tokens, u.additional_input_tokens, u.output_tokens, u.additional_output_tokens,
            u.reported_responses, j.requests_started)));
    } else {
        info = info.push(muted(
            d,
            "Nhà cung cấp chưa báo số token. Chưa xác định được chi phí.",
        ));
    }
    if let Some(p) = a
        .catalog
        .items
        .iter()
        .find(|e| matches(j, e))
        .and_then(|e| e.progress.as_ref().ok())
    {
        info = info.push(muted(
            d,
            if p.pdf_ready {
                "PDF hiện có thể mở."
            } else {
                "Chưa xuất PDF cho bản dịch hiện tại."
            },
        ));
    }
    if !j.detail.is_empty() {
        info = info.push(muted(d, &j.detail));
    }
    if current(j) {
        info = info.push(
            row![
                action(
                    d,
                    "Dùng cấu hình tác vụ",
                    av.idle.then_some(Message::UseJobSettings(j.id)),
                    false,
                    false
                ),
                action(
                    d,
                    "Hủy tác vụ",
                    (!a.busy && j.control != "cancel")
                        .then_some(Message::QueueControl(j.id, Control::Cancel)),
                    false,
                    true
                )
            ]
            .spacing(10),
        );
    }
    container(info)
        .width(Length::Fill)
        .padding(14)
        .style(move |_| fill(d.ink().scale_alpha(0.045), 10.))
        .into()
}

pub(super) fn view<'a>(a: &'a App, av: &Available) -> Element<'a, Message> {
    let d = a.visual();
    let matching = crate::queue_spec(a).ok();
    let same = |j: &Job| matching.as_ref().is_some_and(|s| compatible(s, j));
    let start = av.idle
        && matching.is_some()
        && a.jobs
            .iter()
            .any(|j| j.state == "running" || (j.state == "queued" && same(j)));
    let has_pending = a
        .jobs
        .iter()
        .any(|j| matches!(j.state.as_str(), "queued" | "running"));

    let mut col = column![row![
        title(d, "Hàng đợi").width(Length::Fill),
        with_icon(
            a,
            Icon::Play,
            "Chạy hàng đợi",
            start.then_some(Message::StartQueue),
            true
        ),
        with_icon(
            a,
            Icon::Pause,
            "Tạm dừng tất cả",
            (!a.busy && has_pending).then_some(Message::StopTranslation),
            false
        )
    ]
    .spacing(10)
    .align_y(Alignment::Center)]
    .spacing(16);
    if let Some(err) = &a.queue_error {
        col = col.push(status(
            d,
            format!("Không đọc được hàng đợi · {err}"),
            Tone::Error,
        ));
    }
    if a.jobs.is_empty() {
        col = col.push(muted(
            d,
            if a.queue_loading {
                "Đang đọc hàng đợi…"
            } else {
                "Chưa có tác vụ. Chọn sách từ thư viện để bắt đầu."
            },
        ));
    }
    let page = a
        .jobs
        .iter()
        .skip(a.queue_page * 20)
        .take(20)
        .collect::<Vec<_>>();
    for active in [true, false] {
        let mut list = column![].spacing(12);
        let mut n = 0;
        for j in page.iter().copied().filter(|j| current(j) == active) {
            if n > 0 {
                list = list.push(iced::widget::rule::horizontal(1));
            }
            list = list.push(line(a, j));
            if a.reader.job == Some(j.id) {
                list = list.push(details(a, j, same(j), av));
            }
            n += 1;
        }
        if n > 0 {
            let label = if active {
                "Phiên dịch hiện tại"
            } else {
                "Lịch sử"
            };
            col = col
                .push(heading(d, format!("{label}  ·  {n}")).size(18))
                .push(panel(d, list, false));
            if active {
                col=col.push(muted(d,"Trạng thái được lưu trong hàng đợi. Khi tạm dừng, yêu cầu đang xử lý có thể hoàn tất. Xếp lại đưa tác vụ về trạng thái chờ và giữ các khối đã lưu."));
            }
        }
    }
    let pages = a.jobs.len().div_ceil(20);
    if pages > 1 {
        col = col.push(
            row![
                action(
                    d,
                    "Trang trước",
                    (a.queue_page > 0)
                        .then_some(Message::QueuePage(a.queue_page.saturating_sub(1))),
                    false,
                    false
                ),
                body(d, format!("{} / {pages}", a.queue_page + 1)),
                action(
                    d,
                    "Trang sau",
                    (a.queue_page + 1 < pages).then_some(Message::QueuePage(a.queue_page + 1)),
                    false,
                    false
                )
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        );
    }
    col.push(panel(d,column![heading(d,format!("{} · {}",a.engine.engine,a.engine.model)),
        muted(d,"Chỉ chạy tác vụ khớp nhà cung cấp, mô hình và địa chỉ đã chọn. Xác nhận lại quyền gửi dữ liệu khi mở phiên mới. Hủy tác vụ vẫn giữ bản dịch."),
        row![action(d,"Cấu hình AI",Some(Message::Navigate(Page::Engine)),false,false),action(d,"Thêm sách",Some(Message::Navigate(Page::Setup)),false,false)].spacing(10)
    ].spacing(10),false)).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn job_display_requires_the_same_book_and_session() {
        let job: Job = serde_json::from_value(serde_json::json!({
            "id":1,"book_key":"one","book_id":"original","state":"paused","control":"","detail":"",
            "chunks_started":0, "requests_started":0,
            "spec":{"engine":"ollama","model":"demo","local_url":"https://example.invalid",
              "cloud_consent":false,"remote_consent":true,"max_chunks":null,"max_requests":null}
        }))
        .unwrap();
        let mut entry = Entry {
            key: job.book_key.clone(),
            book_id: Some(job.book_id.clone()),
            directory: Default::default(),
            title: String::new(),
            added: None,
            cover: None,
            analysis: None,
            quality: None,
            progress: Ok(Default::default()),
        };
        assert!(matches(&job, &entry));
        entry.book_id = Some("replacement".into());
        assert!(!matches(&job, &entry));
        entry.book_id = None;
        assert!(!matches(&job, &entry));
        let mut session = job.spec.clone();
        assert!(compatible(&session, &job));
        session.remote_consent = false;
        assert!(!compatible(&session, &job));
        session.remote_consent = true;
        session.model = "another".into();
        assert!(!compatible(&session, &job));
    }
}
