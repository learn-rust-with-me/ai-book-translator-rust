//! Keyboard-accessible alternative to pointer controls. This parser maps a
//! bounded vocabulary to existing application messages; it never executes shell.
use super::{
    ui::{Available, PAGES},
    App, Design, Engine, Field, Message, Page, Provider,
};

pub const HELP: &str = "page 1..9 | refresh | pick pdf/work/font/backend | pick pdfs | select all books | clear books\nstart selected | copy selected | retry covers | select book <key> | unselect book <key>\nregister | save | ai workspace/ollama/openai/gemini/claude | save ai\nstart translation | stop translation | start queue | pause all jobs | pause job <id> | resume job <id> | cancel job <id> | start mcp | stop mcp\ntest | copy local | tunnel ngrok/named/quick | start tunnel | stop tunnel\nretry on/off | copy public | build | open pdf | copy instructions\nbook <checkpoint name> | theme <name> | import theme | export theme | remove theme\nradius <0..64> | gap <4..48> | reverse layout | reset layout | help\nset pdf/work/font/backend/port/public/model/local/limit/requests <value> (use blank for empty)";

pub fn resolve(a: &App, command: &str) -> Result<Message, String> {
    let av = Available::new(a);
    let raw = command.trim();
    let lower = raw.to_ascii_lowercase();
    let allowed =
        |ok: bool, msg: Message, reason: &str| if ok { Ok(msg) } else { Err(reason.to_owned()) };
    let idle_reason = "Tác vụ chưa khả dụng; kiểm tra trạng thái hoặc cấu hình trước.";
    match lower.as_str() {
        "help" => Ok(Message::Navigate(Page::Help)),
        "refresh" => allowed(av.refresh, Message::Refresh, idle_reason),
        "pick pdfs" => allowed(av.edit_book, Message::PickMany, idle_reason),
        "select all books" => Ok(Message::SelectAllCatalog),
        "clear books" => Ok(Message::ClearCatalogSelection),
        "start selected" => allowed(av.batch_worker, Message::StartSelected, idle_reason),
        "copy selected" => allowed(
            !a.catalog.selected.is_empty(),
            Message::CopySelected,
            "Chọn ít nhất một sách.",
        ),
        "retry covers" => Ok(Message::RetryCovers),
        "pick pdf" => allowed(av.edit_book, Message::Pick(Field::Source), idle_reason),
        "pick work" => allowed(av.edit_book, Message::Pick(Field::Work), idle_reason),
        "pick font" => allowed(av.edit_book, Message::Pick(Field::Font), idle_reason),
        "pick backend" => allowed(av.idle, Message::Pick(Field::Backend), idle_reason),
        "register" => allowed(
            av.register,
            Message::Init,
            "Cần chọn PDF và dừng worker trước khi đăng ký.",
        ),
        "save" => Ok(Message::SaveConfig),
        "save ai" => Ok(Message::SaveEngine),
        "start translation" => allowed(
            av.start_worker,
            Message::StartTranslation,
            "Kiểm tra sách, model, API key (nếu cần), giới hạn khối và dừng MCP trước.",
        ),
        "start queue" => allowed(av.idle, Message::StartQueue, idle_reason),
        "stop translation" | "pause all jobs" => {
            allowed(!a.busy, Message::StopTranslation, idle_reason)
        }
        "start mcp" => allowed(av.idle, Message::Start, idle_reason),
        "stop mcp" => allowed(a.child.is_some(), Message::Stop, "MCP chưa chạy."),
        "test" => allowed(!a.probe_busy, Message::TestMcp, "Đang kiểm tra kết nối."),
        "copy local" => Ok(Message::CopyMcp),
        "start tunnel" => allowed(
            av.start_tunnel,
            Message::StartTunnel,
            "Cần MCP do GUI quản lý và OAuth đã xác minh.",
        ),
        "stop tunnel" => allowed(a.tunnel.active(), Message::StopTunnel, "Tunnel chưa chạy."),
        "retry on" => Ok(Message::Retry(true)),
        "retry off" => Ok(Message::Retry(false)),
        "copy public" => allowed(
            a.tunnel.verified,
            Message::CopyPublic,
            "Public HTTPS chưa được xác minh.",
        ),
        "build" => allowed(
            av.build,
            Message::Build,
            "Chỉ xuất PDF khi đã lưu đủ bản dịch và PDF chưa có.",
        ),
        "open pdf" => allowed(av.open_pdf, Message::OpenPdf, "PDF chưa sẵn sàng."),
        "copy instructions" => Ok(Message::CopyInstructions),
        "import theme" => Ok(Message::ImportTheme),
        "export theme" => allowed(
            matches!(a.design, Design::Custom(_) | Design::Professional),
            Message::ExportTheme,
            "Chọn theme tùy chỉnh hoặc Professional để xuất.",
        ),
        "remove theme" => allowed(
            matches!(a.design, Design::Custom(_)),
            Message::RemoveTheme,
            "Không xóa theme tích hợp.",
        ),
        "reverse layout" => Ok(Message::ReverseLayout),
        "reset layout" => Ok(Message::ResetLayout),
        _ => {
            let (verb, arg) = raw
                .split_once(' ')
                .ok_or_else(|| "Lệnh không hợp lệ. Nhập help để xem danh sách.".to_owned())?;
            let arg = arg.trim();
            match verb.to_ascii_lowercase().as_str() {
                "set" => {
                    let (field, value) = arg
                        .split_once(' ')
                        .ok_or_else(|| "Ví dụ: set model qwen2.5:7b".to_owned())?;
                    let value = if value.trim() == "blank" {
                        String::new()
                    } else {
                        value.trim().to_owned()
                    };
                    let (ok, message) =
                        match field.to_ascii_lowercase().as_str() {
                            "pdf" => (av.edit_book, Message::Change(Field::Source, value)),
                            "work" => (av.edit_book, Message::Change(Field::Work, value)),
                            "font" => (av.edit_book, Message::Change(Field::Font, value)),
                            "backend" => (av.idle, Message::Change(Field::Backend, value)),
                            "port" => (av.idle, Message::Change(Field::Port, value)),
                            "public" => (
                                av.idle && a.config.provider != Provider::Quick,
                                Message::Change(Field::PublicUrl, value),
                            ),
                            "model" => (a.worker.is_none(), Message::Model(value)),
                            "local" => (
                                a.worker.is_none() && a.engine.engine == Engine::Ollama,
                                Message::LocalUrl(value),
                            ),
                            "limit" => (a.worker.is_none(), Message::ChunkLimit(value)),
                            "requests" => (a.worker.is_none(), Message::RequestLimit(value)),
                            _ => return Err(
                                "Trường không hỗ trợ; không nhập API key hoặc secret vào ô lệnh"
                                    .into(),
                            ),
                        };
                    allowed(ok, message, idle_reason)
                }
                "pause" | "resume" | "cancel" => {
                    let id = arg
                        .strip_prefix("job ")
                        .and_then(|s| s.parse::<i64>().ok())
                        .ok_or_else(|| "Dùng pause/resume/cancel job <id>".to_owned())?;
                    let c = match verb.to_ascii_lowercase().as_str() {
                        "pause" => task_scheduler::Control::Pause,
                        "resume" => task_scheduler::Control::Resume,
                        _ => task_scheduler::Control::Cancel,
                    };
                    allowed(
                        !a.busy && a.jobs.iter().any(|j| j.id == id),
                        Message::QueueControl(id, c),
                        "Job không có trong thư viện đang chọn hoặc ứng dụng đang bận.",
                    )
                }
                "page" => arg
                    .parse::<usize>()
                    .ok()
                    .and_then(|n| n.checked_sub(1))
                    .and_then(|n| PAGES.get(n))
                    .map(|(p, _)| Message::Navigate(*p))
                    .ok_or_else(|| "Chọn page 1..9".into()),
                "ai" => {
                    let e = match arg.to_ascii_lowercase().as_str() {
                        "workspace" => Engine::Workspace,
                        "ollama" => Engine::Ollama,
                        "openai" => Engine::Openai,
                        "gemini" => Engine::Gemini,
                        "claude" => Engine::Claude,
                        _ => return Err("Nhà cung cấp AI không hợp lệ".into()),
                    };
                    allowed(a.worker.is_none(), Message::ChooseEngine(e), idle_reason)
                }
                "tunnel" => {
                    let p = match arg.to_ascii_lowercase().as_str() {
                        "ngrok" => Provider::Ngrok,
                        "named" => Provider::Cloudflare,
                        "quick" => Provider::Quick,
                        _ => return Err("Tunnel provider không hợp lệ".into()),
                    };
                    allowed(
                        av.change_provider,
                        Message::Provider(p),
                        "Dừng MCP/tunnel trước khi đổi provider.",
                    )
                }
                "select" | "unselect" => {
                    let key = arg
                        .strip_prefix("book ")
                        .ok_or_else(|| "Dùng select book <key>".to_owned())?;
                    let b = a
                        .books
                        .iter()
                        .find(|b| b.as_str() == key)
                        .ok_or_else(|| "Không tìm thấy checkpoint.".to_owned())?;
                    Ok(Message::SelectCatalog(
                        b.clone(),
                        verb.eq_ignore_ascii_case("select"),
                    ))
                }
                "book" => {
                    let b = a
                        .books
                        .iter()
                        .find(|b| b.as_str() == arg)
                        .ok_or_else(|| "Không tìm thấy tên checkpoint chính xác.".to_owned())?;
                    allowed(av.edit_book, Message::SelectBook(b.clone()), idle_reason)
                }
                "theme" => Design::ALL
                    .into_iter()
                    .chain(a.themes.iter().copied().map(Design::Custom))
                    .find(|d| d.to_string().eq_ignore_ascii_case(arg))
                    .map(Message::ChangeDesign)
                    .ok_or_else(|| "Không tìm thấy theme".into()),
                "radius" | "gap" => {
                    let v = arg
                        .parse::<u16>()
                        .map_err(|_| "Cần nhập số nguyên".to_owned())?;
                    let radius = verb.eq_ignore_ascii_case("radius");
                    allowed(
                        matches!(a.design, Design::Custom(_))
                            && if radius {
                                v <= 64
                            } else {
                                (4..=48).contains(&v)
                            },
                        if radius {
                            Message::EditRadius(v)
                        } else {
                            Message::EditGap(v)
                        },
                        "Chọn theme tùy chỉnh; radius 0–64, gap 4–48.",
                    )
                }
                _ => Err("Lệnh không hợp lệ. Nhập help để xem danh sách.".into()),
            }
        }
    }
}
