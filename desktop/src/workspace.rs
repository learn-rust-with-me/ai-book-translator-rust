//! Local CAT workspace: asynchronous database operations and isolated PDF preview.
use super::ui::{action, body, heading, muted, panel, title};
use super::{backend_command, App, Message as AppMessage, Page};
use ai_book_translator::Book;
use iced::{
    widget::{column, container, image, pick_list, row, scrollable, text_editor, text_input},
    ContentFit, Element, Length, Task,
};
use serde_json::Value;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub enum Message {
    Open(String),
    Reload,
    Filter(Filter),
    Offset(i64),
    Select(i64),
    Edit(text_editor::Action),
    Save,
    Discard,
    HistoryOffset(i64),
    Restore(i64),
    Glossary,
    GlobalEdit(text_editor::Action),
    BookEdit(text_editor::Action),
    SaveGlossary,
    DiscardGlossary,
    Preview(bool, u32),
    PageInput(String),
    GoPage,
    Build,
    Done(Result<Reply, String>),
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Filter {
    #[default]
    All,
    Saved,
    Pending,
    Flagged,
    Unchecked,
}
impl Filter {
    const ALL: [Self; 5] = [
        Self::All,
        Self::Saved,
        Self::Pending,
        Self::Flagged,
        Self::Unchecked,
    ];
    fn key(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Saved => "saved",
            Self::Pending => "pending",
            Self::Flagged => "flagged",
            Self::Unchecked => "unchecked",
        }
    }
}
impl std::fmt::Display for Filter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::All => "Tất cả khối",
            Self::Saved => "Đã dịch",
            Self::Pending => "Chưa dịch",
            Self::Flagged => "Có cảnh báo QA",
            Self::Unchecked => "Chưa có QA",
        })
    }
}
#[derive(Clone, Debug)]
struct Target {
    parent: PathBuf,
    key: String,
    identity: Option<String>,
}
impl Target {
    fn book(&self) -> Result<Book, String> {
        let p = security_core::direct_book(&self.parent, &self.key).map_err(err)?;
        let b = Book::open(&p).map_err(err)?;
        if let Some(id) = &self.identity {
            if b.progress().map_err(err)?["book_id"].as_str() != Some(id.as_str()) {
                return Err("Checkpoint identity changed; reopen from library".into());
            }
        }
        Ok(b)
    }
}
#[derive(Clone, Debug)]
pub enum Reply {
    List(Value, String),
    Block(Value, Value, Value),
    History(Value),
    Saved(Value),
    Glossary(Value),
    GlossarySaved(Value),
    Preview {
        data: Vec<u8>,
        page: u32,
        pages: u32,
        translated: bool,
    },
    Built,
}
#[derive(Default)]
pub struct State {
    target: Option<Target>,
    filter: Filter,
    offset: i64,
    list: Value,
    block: Value,
    history: Value,
    editor: text_editor::Content,
    baseline: String,
    glossary: Value,
    global: text_editor::Content,
    terms: text_editor::Content,
    global_base: String,
    terms_base: String,
    busy: bool,
    mutating: bool,
    notice: String,
    preview: Option<image::Handle>,
    preview_page: u32,
    preview_pages: u32,
    translated: bool,
    page_input: String,
}
fn content(c: &text_editor::Content) -> String {
    c.lines()
        .map(|l| l.text.into_owned())
        .collect::<Vec<_>>()
        .join("\n")
}
fn strv(v: &Value, k: &str) -> String {
    v[k].as_str().unwrap_or("").to_owned()
}
fn int(v: &Value, k: &str) -> i64 {
    v[k].as_i64().unwrap_or(0)
}
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
impl State {
    fn dirty(&self) -> bool {
        (!self.block.is_null() && content(&self.editor) != self.baseline) || self.glossary_dirty()
    }
    fn glossary_dirty(&self) -> bool {
        !self.glossary.is_null()
            && (content(&self.global) != self.global_base
                || content(&self.terms) != self.terms_base)
    }
    fn load_block(&mut self, b: Value, h: Value) {
        self.editor = text_editor::Content::with_text(&strv(&b, "translation"));
        self.baseline = content(&self.editor);
        self.block = b;
        self.history = h;
    }
    fn load_glossary(&mut self, g: Value) {
        self.global = text_editor::Content::with_text(&strv(&g, "global"));
        self.terms = text_editor::Content::with_text(&strv(&g, "book"));
        self.global_base = content(&self.global);
        self.terms_base = content(&self.terms);
        self.glossary = g;
    }
}
fn task(
    s: &mut State,
    f: impl FnOnce() -> Result<Reply, String> + Send + 'static,
) -> Task<AppMessage> {
    s.busy = true;
    s.notice = "Đang xử lý…".into();
    Task::perform(
        async move {
            tokio::task::spawn_blocking(f)
                .await
                .map_err(err)
                .and_then(|x| x)
        },
        |r| AppMessage::Workspace(Message::Done(r)),
    )
}
fn list(s: &mut State) -> Task<AppMessage> {
    let Some(t) = s.target.clone() else {
        return Task::none();
    };
    let f = s.filter;
    let o = s.offset;
    task(s, move || {
        let b = t.book()?;
        Ok(Reply::List(
            b.workspace_blocks(f.key(), o).map_err(err)?,
            strv(&b.progress().map_err(err)?, "book_id"),
        ))
    })
}
fn select(s: &mut State, id: i64) -> Task<AppMessage> {
    let Some(t) = s.target.clone() else {
        return Task::none();
    };
    let f = s.filter;
    let o = s.offset;
    task(s, move || {
        let b = t.book()?;
        Ok(Reply::Block(
            b.workspace_block(id).map_err(err)?,
            b.workspace_history(id, 0).map_err(err)?,
            b.workspace_blocks(f.key(), o).map_err(err)?,
        ))
    })
}
fn backend(root: &Path, exe: &str, book: &Book, args: &[&str]) -> Result<Value, String> {
    let mut c = backend_command(root, exe)?;
    let o = c
        .arg("--work")
        .arg(book.root())
        .args(args)
        .output()
        .map_err(err)?;
    if !o.status.success() {
        return Err(String::from_utf8_lossy(&o.stderr)
            .chars()
            .take(4096)
            .collect());
    }
    serde_json::from_slice(&o.stdout).map_err(err)
}
fn writable(a: &App) -> bool {
    !a.busy && a.worker.is_none() && a.child.is_none()
}
pub fn update(a: &mut App, m: Message) -> Task<AppMessage> {
    let can_write = writable(a);
    let s = &mut a.workspace;
    if s.busy && !matches!(&m, Message::Done(_)) {
        return Task::none();
    }
    match m {
        Message::Open(key) => {
            a.page = Page::Workspace;
            if s.dirty() {
                s.notice = "Lưu hoặc bỏ thay đổi hiện tại trước khi đổi sách.".into();
                return Task::none();
            }
            if !a.catalog.items.iter().any(|e| e.key == key) {
                s.notice = "Sách không có trong thư viện hiện tại.".into();
                return Task::none();
            }
            *s = State::default();
            s.target = Some(Target {
                parent: a.catalog.parent.clone(),
                key,
                identity: None,
            });
            return list(s);
        }
        Message::Reload => {
            if s.dirty() {
                s.notice = "Lưu hoặc bỏ bản nháp trước khi tải lại.".into()
            } else if s.block.is_null() {
                return list(s);
            } else {
                let id = int(&s.block, "id");
                return select(s, id);
            }
        }
        Message::Filter(f) => {
            s.filter = f;
            s.offset = 0;
            return list(s);
        }
        Message::Offset(o) => {
            s.offset = o.max(0);
            return list(s);
        }
        Message::Select(id) => {
            if s.dirty() {
                s.notice = "Lưu hoặc bỏ thay đổi trước khi chuyển khối.".into();
            } else {
                return select(s, id);
            }
        }
        Message::Edit(act) => {
            if can_write && s.block["editable"] == true {
                s.editor.perform(act)
            }
        }
        Message::Discard => {
            s.editor = text_editor::Content::with_text(&strv(&s.block, "translation"));
            s.baseline = content(&s.editor);
            s.notice = "Đã bỏ bản nháp.".into()
        }
        Message::Save => {
            if !can_write || s.block["editable"] != true || content(&s.editor) == s.baseline {
                return Task::none();
            };
            let Some(t) = s.target.clone() else {
                return Task::none();
            };
            let id = int(&s.block, "id");
            let token = strv(&s.block, "token");
            let identity = strv(&s.block, "book_id");
            let text = content(&s.editor);
            a.busy = true;
            s.mutating = true;
            return task(s, move || {
                Ok(Reply::Saved(
                    t.book()?
                        .revise_translation(&identity, id, &token, &text)
                        .map_err(err)?,
                ))
            });
        }
        Message::HistoryOffset(o) => {
            let Some(t) = s.target.clone() else {
                return Task::none();
            };
            if s.block.is_null() {
                return Task::none();
            }
            let id = int(&s.block, "id");
            return task(s, move || {
                Ok(Reply::History(
                    t.book()?.workspace_history(id, o).map_err(err)?,
                ))
            });
        }
        Message::Restore(rev) => {
            if can_write && s.block["editable"] == true && content(&s.editor) == s.baseline {
                if let Some(v) = s.history["revisions"]
                    .as_array()
                    .and_then(|rows| rows.iter().find(|r| int(r, "revision_id") == rev))
                {
                    s.editor = text_editor::Content::with_text(&strv(v, "previous_text"));
                    s.notice = "Đã nạp bản cũ vào bản nháp; nhấn lưu để tạo revision mới.".into()
                }
            }
        }
        Message::Glossary => {
            if s.glossary_dirty() {
                s.notice = "Lưu hoặc bỏ bản nháp thuật ngữ trước.".into();
                return Task::none();
            }
            let Some(t) = s.target.clone() else {
                return Task::none();
            };
            return task(s, move || {
                Ok(Reply::Glossary(
                    t.book()?.workspace_glossary().map_err(err)?,
                ))
            });
        }
        Message::GlobalEdit(act) => {
            if can_write && !s.glossary.is_null() {
                s.global.perform(act)
            }
        }
        Message::BookEdit(act) => {
            if can_write && !s.glossary.is_null() {
                s.terms.perform(act)
            }
        }
        Message::DiscardGlossary => {
            let old = s.glossary.clone();
            s.load_glossary(old);
            s.notice = "Đã bỏ bản nháp thuật ngữ.".into()
        }
        Message::SaveGlossary => {
            if !can_write || !s.glossary_dirty() {
                return Task::none();
            }
            let Some(t) = s.target.clone() else {
                return Task::none();
            };
            let g = content(&s.global);
            let b = content(&s.terms);
            let expected = s.glossary.clone();
            a.busy = true;
            s.mutating = true;
            return task(s, move || {
                Ok(Reply::GlossarySaved(
                    t.book()?
                        .workspace_set_glossary(&g, &b, &expected)
                        .map_err(err)?,
                ))
            });
        }
        Message::PageInput(v) => s.page_input = v.chars().take(8).collect(),
        Message::GoPage => {
            if let Ok(p) = s.page_input.parse::<u32>() {
                let translated = s.translated;
                return update(a, Message::Preview(translated, p));
            }
            s.notice = "Nhập số trang từ 1.".into()
        }
        Message::Preview(translated, page) => {
            let Some(t) = s.target.clone() else {
                return Task::none();
            };
            if page == 0 {
                return Task::none();
            }
            let root = a.root.clone();
            let exe = a.backend.clone();
            return task(s, move || {
                let b = t.book()?;
                let dir = tempfile::tempdir().map_err(err)?;
                let output = dir.path().join("page.png");
                let p = page.to_string();
                let path = output.to_str().ok_or("Invalid temporary path")?;
                let mut args = vec!["preview-page", "--page", &p, "--output", path];
                if translated {
                    args.push("--translated")
                }
                let meta = backend(&root, &exe, &b, &args)?;
                let data = security_core::bounded_read(&output, 16 * 1024 * 1024).map_err(err)?;
                Ok(Reply::Preview {
                    data,
                    page,
                    pages: meta["pages"].as_u64().unwrap_or(0) as u32,
                    translated,
                })
            });
        }
        Message::Build => {
            if !can_write || s.dirty() {
                s.notice = "Lưu bản nháp và dừng MCP/worker trước khi xuất PDF.".into();
                return Task::none();
            }
            let Some(t) = s.target.clone() else {
                return Task::none();
            };
            let root = a.root.clone();
            let exe = a.backend.clone();
            a.busy = true;
            s.mutating = true;
            return task(s, move || {
                let b = t.book()?;
                backend(&root, &exe, &b, &["build"])?;
                Ok(Reply::Built)
            });
        }
        Message::Done(r) => {
            s.busy = false;
            if s.mutating {
                a.busy = false;
                s.mutating = false;
            }
            match r {
                Err(e) => s.notice = e,
                Ok(Reply::List(v, id)) => {
                    s.offset = int(&v, "offset");
                    s.list = v;
                    if let Some(t) = &mut s.target {
                        t.identity = Some(id)
                    }
                    s.notice = "Đã tải danh sách khối.".into()
                }
                Ok(Reply::Block(b, h, l)) => {
                    s.offset = int(&l, "offset");
                    s.list = l;
                    s.load_block(b, h);
                    s.notice="Đã tải khối; QA là kiểm tra quy tắc, không xác nhận độ chính xác ngữ nghĩa.".into()
                }
                Ok(Reply::History(h)) => {
                    s.history = h;
                    s.notice = "Đã tải lịch sử.".into()
                }
                Ok(Reply::Saved(v)) => {
                    s.preview = None;
                    s.preview_pages = 0;
                    s.baseline = content(&s.editor);
                    let id = int(&v, "chunk_id");
                    s.block = Value::Null;
                    return select(s, id);
                }
                Ok(Reply::Glossary(g)) | Ok(Reply::GlossarySaved(g)) => {
                    s.load_glossary(g);
                    s.notice = "Thuật ngữ hiện tại đã được tải. Các QA cũ chưa tự tính lại.".into()
                }
                Ok(Reply::Preview {
                    data,
                    page,
                    pages,
                    translated,
                }) => {
                    s.preview = Some(image::Handle::from_bytes(data));
                    s.preview_page = page;
                    s.preview_pages = pages;
                    s.translated = translated;
                    s.page_input = page.to_string();
                    s.notice = "Đã render trang PDF.".into()
                }
                Ok(Reply::Built) => {
                    s.preview = None;
                    s.preview_pages = 0;
                    s.notice = "PDF hiện tại đã sẵn sàng.".into()
                }
            }
        }
    }
    Task::none()
}
fn msg(m: Message) -> AppMessage {
    AppMessage::Workspace(m)
}
fn button<'a>(
    d: iced_design_framework::Design,
    label: &str,
    m: Message,
    enabled: bool,
    primary: bool,
) -> Element<'a, AppMessage> {
    action(d, label, enabled.then(|| msg(m)), primary, false)
}
fn editor_style(
    d: iced_design_framework::Design,
    status: text_editor::Status,
) -> text_editor::Style {
    use iced::widget::text_input::Status as Input;
    let focused = matches!(status, text_editor::Status::Focused { .. });
    let input = match status {
        text_editor::Status::Active | text_editor::Status::Focused { .. } => Input::Active,
        text_editor::Status::Hovered => Input::Hovered,
        text_editor::Status::Disabled => Input::Disabled,
    };
    let mut t = d.input(input);
    if focused {
        t.border.color = d.primary();
        t.border.width = 3.0;
    }
    text_editor::Style {
        background: t.background,
        border: t.border,
        placeholder: t.placeholder,
        value: t.value,
        selection: t.selection,
    }
}
pub fn view(a: &App) -> Element<'_, AppMessage> {
    let d = a.design;
    let u = iced_design_framework::professional::ui();
    let s = &a.workspace;
    let idle = !s.busy;
    let write = idle && writable(a);
    let selected = s.target.is_some();
    let mut out = column![
        title(d, "Không gian hiệu đính"),
        muted(d, "PDF Viewer · Bilingual Editor · Glossary · QA · Export"),
        body(d, &s.notice)
    ]
    .spacing(12);
    if !selected {
        return out
            .push(panel(
                d,
                column![
                    body(d, "Mở một sách từ thư viện để xem PDF và hiệu đính."),
                    action(
                        d,
                        "Thư viện sách",
                        Some(AppMessage::Navigate(Page::Setup)),
                        true,
                        false
                    )
                ]
                .spacing(8),
                false,
            ))
            .into();
    }
    let key = &s.target.as_ref().unwrap().key;
    let relevant = a.catalog.parent == s.target.as_ref().unwrap().parent;
    let attempts: u64 = if relevant {
        a.jobs
            .iter()
            .filter(|j| {
                j.book_key.as_str() == key.as_str()
                    && s.target.as_ref().and_then(|t| t.identity.as_deref())
                        == Some(j.book_id.as_str())
            })
            .map(|j| j.requests_started.max(0) as u64)
            .fold(0, u64::saturating_add)
    } else {
        0
    };
    out = out.push(heading(d, key));
    if relevant {
        out=out.push(muted(d,format!("HTTP attempts từ danh sách job đã tải: {attempts} · không phải token hoặc chi phí API.")));
    }
    out = out.push(
        row![
            button(
                d,
                "PDF gốc · trang 1",
                Message::Preview(false, 1),
                idle,
                false
            ),
            button(
                d,
                "PDF dịch · trang 1",
                Message::Preview(true, 1),
                idle,
                false
            ),
            button(d, "Xuất lại PDF", Message::Build, write && !s.dirty(), true)
        ]
        .spacing(8)
        .wrap(),
    );
    if !s.block.is_null() {
        out = out.push(button(
            d,
            "Xem trang nguồn của khối",
            Message::Preview(false, int(&s.block, "page") as u32),
            idle,
            false,
        ));
    }
    if let Some(img) = &s.preview {
        let p = s.preview_page;
        let n = s.preview_pages;
        out = out.push(panel(
            d,
            column![
                row![
                    button(
                        d,
                        "Trang trước",
                        Message::Preview(s.translated, p.saturating_sub(1)),
                        idle && p > 1,
                        false
                    ),
                    body(
                        d,
                        format!(
                            "{} · {p}/{n}",
                            if s.translated {
                                "PDF dịch"
                            } else {
                                "PDF gốc"
                            }
                        )
                    ),
                    text_input("Trang", &s.page_input)
                        .width(75)
                        .on_input(|x| msg(Message::PageInput(x)))
                        .on_submit(msg(Message::GoPage)),
                    button(d, "Đi", Message::GoPage, idle, false),
                    button(
                        d,
                        "Trang sau",
                        Message::Preview(s.translated, p.saturating_add(1)),
                        idle && p < n,
                        false
                    )
                ]
                .spacing(6)
                .wrap(),
                container(
                    image(img.clone())
                        .width(Length::Fill)
                        .height(Length::Fixed(u.workspace_preview_height as f32))
                        .content_fit(ContentFit::Contain)
                )
                .width(Length::Fill)
            ]
            .spacing(8),
            false,
        ));
    }
    out = out.push(
        row![
            heading(d, "Khối văn bản"),
            button(d, "Tải lại", Message::Reload, idle && !s.dirty(), false)
        ]
        .spacing(8)
        .wrap(),
    );
    let offset = int(&s.list, "offset");
    let total = int(&s.list, "total");
    out = out
        .push(
            row![
                pick_list(Filter::ALL.to_vec(), Some(s.filter), |f| msg(
                    Message::Filter(f)
                ))
                .width(Length::Fill),
                button(
                    d,
                    "Trang trước",
                    Message::Offset(offset.saturating_sub(12)),
                    idle && offset > 0,
                    false
                ),
                button(
                    d,
                    "Trang sau",
                    Message::Offset(offset + 12),
                    idle && offset + 12 < total,
                    false
                )
            ]
            .spacing(8)
            .wrap(),
        )
        .push(muted(
            d,
            format!(
                "{}–{} / {} khối",
                if total == 0 { 0 } else { offset + 1 },
                (offset + 12).min(total),
                total
            ),
        ));
    let mut rows = column![].spacing(4);
    if let Some(blocks) = s.list["blocks"].as_array() {
        for b in blocks {
            let id = int(b, "id");
            let status = if b["saved"] != true {
                "chưa dịch".into()
            } else if let Some(n) = b["warning_count"].as_i64() {
                format!("QA {n}")
            } else {
                "chưa có QA".into()
            };
            rows = rows.push(button(
                d,
                &format!(
                    "#{} · trang {} · {} · {} — {}",
                    id,
                    int(b, "page"),
                    strv(b, "kind"),
                    status,
                    strv(b, "excerpt").chars().take(48).collect::<String>()
                ),
                Message::Select(id),
                idle && !s.dirty(),
                s.block["id"].as_i64() == Some(id),
            ));
        }
    }
    out = out.push(panel(d, rows, false));
    if !s.block.is_null() {
        let id = int(&s.block, "id");
        let editable = s.block["editable"] == true;
        let dirty = content(&s.editor) != s.baseline;
        let source = column![
            heading(d, "English · nguồn"),
            scrollable(body(d, strv(&s.block, "source"))).height(u.workspace_editor_height as f32)
        ]
        .spacing(8)
        .width(Length::FillPortion(1));
        let edit = text_editor(&s.editor)
            .height(Length::Fixed(u.workspace_editor_height as f32))
            .font(d.body())
            .size(u32::from(u.body_size))
            .padding(u.input_padding)
            .style(move |_, status| editor_style(d, status));
        let edit = if write && editable {
            edit.on_action(|act| msg(Message::Edit(act)))
        } else {
            edit
        };
        let target = column![heading(d, "Tiếng Việt · bản dịch"), edit]
            .spacing(8)
            .width(Length::FillPortion(1));
        let w = s.block["warnings"]
            .as_array()
            .map(|v| {
                v.iter()
                    .filter_map(Value::as_str)
                    .collect::<Vec<_>>()
                    .join(" · ")
            })
            .unwrap_or_else(|| "Chưa có bản dịch".into());
        out = out.push(panel(
            d,
            column![
                heading(
                    d,
                    format!(
                        "Khối #{id} · trang {} · {}",
                        int(&s.block, "page"),
                        strv(&s.block, "kind")
                    )
                ),
                row![source, target].spacing(12),
                muted(
                    d,
                    if w.is_empty() {
                        "QA: không có cảnh báo theo quy tắc hiện tại".into()
                    } else {
                        format!("QA: {w}")
                    }
                ),
                muted(
                    d,
                    if !editable {
                        "Chỉ đọc: mã được bảo vệ hoặc khối chưa dịch."
                    } else if dirty {
                        "Bản nháp chưa lưu."
                    } else {
                        "Bản dịch đã lưu."
                    }
                ),
                row![
                    button(
                        d,
                        "Lưu hiệu đính",
                        Message::Save,
                        write && editable && dirty,
                        true
                    ),
                    button(d, "Bỏ bản nháp", Message::Discard, idle && dirty, false)
                ]
                .spacing(8)
            ]
            .spacing(10),
            true,
        ));
        let mut hist = column![heading(d, "Lịch sử hiệu đính")].spacing(8);
        if let Some(v) = s.history["revisions"].as_array() {
            for r in v {
                let rev = int(r, "revision_id");
                hist = hist
                    .push(body(
                        d,
                        format!("Revision #{rev} · Unix {}", int(r, "created")),
                    ))
                    .push(muted(
                        d,
                        format!(
                            "Trước: {}",
                            strv(r, "previous_text")
                                .chars()
                                .take(180)
                                .collect::<String>()
                        ),
                    ))
                    .push(muted(
                        d,
                        format!(
                            "Sau: {}",
                            strv(r, "revised_text")
                                .chars()
                                .take(180)
                                .collect::<String>()
                        ),
                    ))
                    .push(muted(
                        d,
                        format!("PDF lưu trữ: {}", r["archived_pdf"].as_str().unwrap_or("—")),
                    ))
                    .push(button(
                        d,
                        "Nạp bản trước vào nháp",
                        Message::Restore(rev),
                        write && editable && !dirty,
                        false,
                    ));
            }
            let o = int(&s.history, "offset");
            hist = hist.push(
                row![
                    button(
                        d,
                        "Mới hơn",
                        Message::HistoryOffset((o - 5).max(0)),
                        idle && o > 0,
                        false
                    ),
                    button(
                        d,
                        "Cũ hơn",
                        Message::HistoryOffset(o + 5),
                        idle && v.len() == 5,
                        false
                    )
                ]
                .spacing(8),
            );
        }
        out = out.push(panel(d, hist, false));
    }
    out = out.push(button(
        d,
        "Mở trình thuật ngữ",
        Message::Glossary,
        idle && !s.glossary_dirty(),
        false,
    ));
    if !s.glossary.is_null() {
        let g = text_editor(&s.global)
            .height(Length::Fixed(u.workspace_glossary_height as f32))
            .font(d.body())
            .size(u32::from(u.body_size))
            .padding(u.input_padding)
            .style(move |_, status| editor_style(d, status));
        let g = if write {
            g.on_action(|x| msg(Message::GlobalEdit(x)))
        } else {
            g
        };
        let b = text_editor(&s.terms)
            .height(Length::Fixed(u.workspace_glossary_height as f32))
            .font(d.body())
            .size(u32::from(u.body_size))
            .padding(u.input_padding)
            .style(move |_, status| editor_style(d, status));
        let b = if write {
            b.on_action(|x| msg(Message::BookEdit(x)))
        } else {
            b
        };
        out = out.push(panel(
            d,
            column![
                heading(d, "Glossary Editor"),
                muted(
                    d,
                    "English = Vietnamese · bản riêng của sách ưu tiên hơn bản dùng chung đã nhập."
                ),
                row![
                    column![body(d, "Global snapshot"), g].width(Length::FillPortion(1)),
                    column![body(d, "Book glossary"), b].width(Length::FillPortion(1))
                ]
                .spacing(10),
                row![
                    button(
                        d,
                        "Lưu thuật ngữ",
                        Message::SaveGlossary,
                        write && s.glossary_dirty(),
                        true
                    ),
                    button(
                        d,
                        "Bỏ bản nháp",
                        Message::DiscardGlossary,
                        idle && s.glossary_dirty(),
                        false
                    )
                ]
                .spacing(8)
            ]
            .spacing(10),
            false,
        ));
    }
    out.into()
}

#[cfg(test)]
mod editor_content_tests {
    use super::*;

    #[test]
    fn preserves_vietnamese_code_and_blank_lines() {
        let input = "Cấp phát bộ nhớ\n\nfn main() {}";
        let editor = text_editor::Content::with_text(input);
        assert_eq!(content(&editor), input);
    }
}
