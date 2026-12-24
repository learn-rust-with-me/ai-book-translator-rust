#![forbid(unsafe_code)]
use iced_design_framework::{layout::Layout, professional, runtime_design, Design, Tokens};
mod catalog;
mod commands;
mod engine;
mod tunnel;
mod ui;
mod workspace;
use catalog::{Catalog, Entry, Filter, ImportReport};
use engine::{Engine, Settings};
use iced::{keyboard, widget::operation, Subscription, Task};
use serde::Deserialize;
use std::{
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use task_scheduler::{Control, Job, Queue, Spec};
use tunnel::{Config, Manager, Probe, Provider};

#[derive(Debug, Clone, Default, Deserialize)]
struct Progress {
    total: u64,
    completed: u64,
    remaining: u64,
    pdf_ready: bool,
}
#[derive(Debug, Clone, Copy)]
enum Field {
    Source,
    Work,
    Font,
    Backend,
    Port,
    PublicUrl,
}
#[derive(Debug, Clone, Copy, PartialEq)]
enum Page {
    Dashboard,
    Setup,
    Help,
    Appearance,
    Engine,
    Connection,
    Security,
    Jobs,
    Workspace,
}
#[derive(Debug, Clone)]
enum Message {
    Interface(ui::Event),
    HostSample(Result<ai_book_translator::deployment::HostSample, String>),
    Workspace(workspace::Message),
    UseJobSettings(i64),
    StartQueue,
    QueueControl(i64, Control),
    QueuePage(usize),
    RequestLimit(String),
    QueueScanned(PathBuf, Result<Vec<Job>, String>),
    QueueWritten(Result<String, String>, bool),
    CloudConsent(bool),
    RemoteConsent(bool),
    Change(Field, String),
    Pick(Field),
    Picked(Field, Option<PathBuf>),
    Navigate(Page),
    Init,
    Refresh,
    Build,
    Start,
    Stop,
    Tick,
    Done(Result<Progress, String>),
    OpenPdf,
    CopyInstructions,
    CopyMcp,
    TestMcp,
    Health(u64, Probe),
    StartTunnel,
    StopTunnel,
    CopyPublic,
    SelectBook(String),
    Provider(Provider),
    SaveConfig,
    Retry(bool),
    ChangeDesign(Design),
    ImportTheme,
    ThemeImported(Result<Tokens, String>),
    ExportTheme,
    ThemeExported(Result<(), String>),
    RemoveTheme,
    ChooseEngine(Engine),
    Model(String),
    LocalUrl(String),
    ChunkLimit(String),
    SaveEngine,
    StartTranslation,
    StopTranslation,
    ReverseLayout,
    ResetLayout,
    EditRadius(u16),
    EditGap(u16),
    CommandInput(String),
    RunCommand,
    FocusCommand,
    TabPressed(bool),
    PickMany,
    PickedMany(Vec<PathBuf>),
    Imported(Result<ImportReport, String>),
    CatalogScanned(PathBuf, u64, Result<Vec<Entry>, String>),
    CoversRendered(PathBuf, Vec<(String, Result<PathBuf, String>)>),
    CatalogQuery(String),
    CatalogFilter(Filter),
    CatalogPage(usize),
    SelectCatalog(String, bool),
    SelectAllCatalog,
    ClearCatalogSelection,
    RetryCovers,
    StartSelected,
    CopySelected,
    OpenBook(String, bool),
    OpenDocumentIndex(String),
}
struct App {
    reader: ui::State,
    host_sample: Option<ai_book_translator::deployment::HostSample>,
    host_sampling: bool,
    last_scan: Option<Instant>,
    workspace: workspace::State,
    jobs: Vec<Job>,
    queue_error: Option<String>,
    queue_loading: bool,
    queue_page: usize,
    cloud_consent: bool,
    remote_consent: bool,
    catalog: Catalog,
    command: String,
    layout: Layout,
    engine: Settings,
    worker: Option<Child>,
    design: Design,
    themes: Vec<Tokens>,
    source: String,
    work: String,
    font: String,
    backend: String,
    port: String,
    root: PathBuf,
    page: Page,
    progress: Option<Progress>,
    child: Option<Child>,
    busy: bool,
    notice: String,
    error: bool,
    healthy: bool,
    tunnel: Manager,
    config: Config,
    public_url: String,
    books: Vec<String>,
    oauth: bool,
    pending: bool,
    resource: Option<String>,
    binding: Option<PathBuf>,
    probe_busy: bool,
    epoch: u64,
    last_probe: Option<Instant>,
    connection: String,
}
fn root() -> PathBuf {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    if let Some(path) = std::env::var_os("BOOK_TRANSLATOR_ROOT") {
        return cwd.join(path);
    }
    let exe = std::env::current_exe().ok();
    if let Some(dir) = exe.as_deref().and_then(Path::parent) {
        if dir.join("installed.marker").is_file() {
            if let Some(base) = std::env::var_os("LOCALAPPDATA") {
                let data = PathBuf::from(base).join("AI Book Translator/data");
                let _ = std::fs::create_dir_all(&data);
                return data;
            }
        }
        if dir.join("portable.marker").is_file() {
            return dir.to_path_buf();
        }
    }
    for start in [Some(cwd.as_path()), exe.as_deref().and_then(Path::parent)]
        .into_iter()
        .flatten()
    {
        for dir in start.ancestors() {
            if dir.join("Cargo.toml").is_file() && dir.join("desktop/Cargo.toml").is_file() {
                return dir.to_path_buf();
            }
        }
    }
    exe.as_deref()
        .and_then(Path::parent)
        .map(Path::to_path_buf)
        .unwrap_or(cwd)
}
fn resolve(root: &Path, value: &str) -> PathBuf {
    root.join(value.trim().trim_matches('"'))
}
fn backend_command(root: &Path, backend: &str) -> Result<Command, String> {
    if !root.is_dir() {
        return Err(format!(
            "Invalid project directory: {}. Check BOOK_TRANSLATOR_ROOT.",
            root.display()
        ));
    }
    let path = resolve(root, backend);
    if !path.is_file() {
        return Err(format!("Backend executable not found: {}. Run cargo build --workspace and select the executable in Settings.", path.display()));
    }
    let mut command = Command::new(&path);
    command.current_dir(root);
    security_core::strip_secrets(&mut command);
    Ok(command)
}
impl Default for App {
    fn default() -> Self {
        Self::from_root(root())
    }
}
impl App {
    fn from_root(root: PathBuf) -> Self {
        let backend = std::env::current_exe()
            .unwrap_or_else(|_| root.join("target/debug/translator-desktop"))
            .with_file_name(if cfg!(windows) {
                "ai-book-translator.exe"
            } else {
                "ai-book-translator"
            });
        let (mut config, load_notice) = match Config::load(&root) {
            Ok(c) => (c, String::new()),
            Err(e) => (Config::default(), format!("Không đọc được cấu hình: {e}")),
        };
        if config.provider != Provider::Quick && config.url().is_empty() {
            if let Ok(u) = std::env::var("BOOK_PUBLIC_URL") {
                if let Ok(u) = tunnel::canonical_url(&u) {
                    config.set_url(u)
                }
            }
        }
        let public_url = config.url().to_owned();
        let (themes, theme_notice) = match runtime_design::load_registry(&root) {
            Ok(v) => (v, None),
            Err(e) => (
                Vec::new(),
                Some(format!("Không đọc được theme registry: {e}")),
            ),
        };
        let (design, appearance_notice) = match Design::load(&root) {
            Ok(d) => (d, None),
            Err(e) => (
                Design::default(),
                Some(format!("Không đọc được appearance: {e}")),
            ),
        };
        let design = match design {
            Design::Custom(t) if !themes.contains(&t) => Design::default(),
            d => d,
        };
        let load_notice = theme_notice.or(appearance_notice).unwrap_or(load_notice);
        Self {
            reader: ui::State::load(&root),
            host_sample: None,
            host_sampling: false,
            last_scan: None,
            workspace: workspace::State::default(),
            jobs: Vec::new(),
            queue_error: None,
            queue_loading: false,
            queue_page: 0,
            cloud_consent: false,
            remote_consent: false,
            catalog: Catalog::default(),
            command: String::new(),
            layout: std::fs::read_to_string(root.join("dashboard-layout.json"))
                .ok()
                .and_then(|v| Layout::parse(&v).ok())
                .unwrap_or_default(),
            engine: Settings::load(&root),
            worker: None,
            design,
            themes,
            source: String::new(),
            work: if config.work.is_empty() {
                root.join("work/book").display().to_string()
            } else {
                config.work.clone()
            },
            font: if config.font.is_empty() {
                if cfg!(windows) {
                    "C:/Windows/Fonts/arial.ttf".into()
                } else {
                    "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf".into()
                }
            } else {
                config.font.clone()
            },
            backend: if config.backend.is_empty() {
                backend.display().to_string()
            } else {
                config.backend.clone()
            },
            port: config.port.clone(),
            root,
            page: Page::Setup,
            progress: None,
            child: None,
            busy: false,
            notice: load_notice,
            error: false,
            healthy: false,
            tunnel: Manager::default(),
            config,
            public_url,
            books: Vec::new(),
            oauth: false,
            pending: false,
            resource: None,
            binding: None,
            probe_busy: false,
            epoch: 0,
            last_probe: None,
            connection: "Chưa kiểm tra kết nối".into(),
        }
    }
}
impl Drop for App {
    fn drop(&mut self) {
        stop_worker(self);
        stop_all(self);
    }
}
fn stop_worker(a: &mut App) {
    if let Some(mut c) = a.worker.take() {
        let _ = c.kill();
        let _ = c.wait();
    }
}
fn queue_spec(a: &App) -> Result<Spec, String> {
    let parse = |s: &str| -> Result<Option<i64>, String> {
        if s.trim().is_empty() {
            Ok(None)
        } else {
            s.trim()
                .parse::<i64>()
                .ok()
                .filter(|n| (1..=10_000_000).contains(n))
                .map(Some)
                .ok_or_else(|| "Giới hạn phải là số nguyên 1–10000000 hoặc để trống".into())
        }
    };
    let local = a.engine.engine == Engine::Ollama;
    let spec = Spec {
        engine: a.engine.engine.cli().into(),
        model: a.engine.model.clone(),
        local_url: if local {
            a.engine.local_url.clone()
        } else {
            String::new()
        },
        cloud_consent: !local && a.cloud_consent,
        remote_consent: local && a.remote_consent,
        max_chunks: parse(&a.engine.max_chunks)?,
        max_requests: parse(&a.engine.max_requests)?,
    };
    spec.validate().map_err(|e| e.to_string())?;
    Ok(spec)
}
fn start_worker(a: &mut App) -> Result<(), String> {
    if a.worker.is_some() || a.child.is_some() || a.busy {
        return Err("Dừng MCP và tác vụ khác trước khi chạy scheduler".into());
    }
    let spec = queue_spec(a)?;
    let mut cmd = backend_command(&a.root, &a.backend)?;
    // Only the current provider's explicit environment credential is passed. Keyring remains available.
    if let Some(k) = a.engine.engine.key() {
        if let Some(v) = std::env::var_os(k) {
            cmd.env(k, v);
        }
    }
    cmd.arg("--work").arg(library_parent(a).join("book")).args([
        "jobs",
        "run",
        "--engine",
        &spec.engine,
        "--model",
        &spec.model,
    ]);
    if spec.engine == "ollama" {
        cmd.arg("--local-url").arg(&spec.local_url);
    }
    if spec.cloud_consent {
        cmd.arg("--allow-cloud");
    }
    if spec.remote_consent {
        cmd.arg("--allow-remote-ollama");
    }
    let dir = a.root.join("logs");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let mut log = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join("translation.log"))
        .map_err(|e| e.to_string())?;
    use std::io::Write;
    let _ = writeln!(log, "\n--- Durable scheduler started ---");
    let err = log.try_clone().map_err(|e| e.to_string())?;
    a.worker = Some(
        cmd.stdout(Stdio::from(log))
            .stderr(Stdio::from(err))
            .spawn()
            .map_err(|e| e.to_string())?,
    );
    Ok(())
}
fn enqueue_job(a: &mut App, keys: Vec<String>) -> Task<Message> {
    if a.busy || a.worker.is_some() || a.child.is_some() {
        return Task::none();
    }
    let spec = match queue_spec(a) {
        Ok(s) => s,
        Err(e) => {
            a.error = true;
            a.notice = e;
            return Task::none();
        }
    };
    let parent = library_parent(a);
    a.busy = true;
    Task::perform(
        async move {
            tokio::task::spawn_blocking(move || {
                Queue::open(&parent)
                    .and_then(|q| q.enqueue(&keys, &spec))
                    .map(|ids| format!("Đã lưu {} công việc vào SQLite", ids.len()))
                    .map_err(|e| e.to_string())
            })
            .await
            .map_err(|e| e.to_string())
            .and_then(|r| r)
        },
        |r| Message::QueueWritten(r, true),
    )
}
fn queue_control_job(a: &mut App, control: Option<(i64, Control)>) -> Task<Message> {
    if a.busy {
        return Task::none();
    }
    let parent = library_parent(a);
    a.busy = true;
    Task::perform(
        async move {
            tokio::task::spawn_blocking(move||{let q=Queue::open(&parent).map_err(|e|e.to_string())?;match control{Some((id,c))=>q.control(id,c).map(|_|format!("Đã ghi yêu cầu {:?} cho job {id}",c)).map_err(|e|e.to_string()),None=>q.pause_all().map(|n|format!("Đã yêu cầu tạm dừng {n} công việc; request đang chạy có thể hoàn tất trước khi dừng")).map_err(|e|e.to_string())}}).await.map_err(|e|e.to_string()).and_then(|r|r)
        },
        |r| Message::QueueWritten(r, false),
    )
}
fn queue_job(a: &mut App) -> Task<Message> {
    if a.queue_loading {
        return Task::none();
    }
    a.queue_loading = true;
    let parent = library_parent(a);
    let p = parent.clone();
    Task::perform(
        async move {
            tokio::task::spawn_blocking(move || {
                if !p.join("scheduler.sqlite").exists() {
                    return Ok(Vec::new());
                }
                Queue::open(&p)
                    .and_then(|q| q.list())
                    .map_err(|e| e.to_string())
            })
            .await
            .map_err(|e| e.to_string())
            .and_then(|r| r)
        },
        move |r| Message::QueueScanned(parent.clone(), r),
    )
}
fn invalidate(a: &mut App) {
    a.epoch = a.epoch.wrapping_add(1);
    a.probe_busy = false;
    a.last_probe = None;
}
fn stop_all(a: &mut App) {
    a.tunnel.stop();
    if let Some(mut c) = a.child.take() {
        let _ = c.kill();
        let _ = c.wait();
    }
    if let Some(p) = a.binding.take() {
        let _ = std::fs::remove_file(p);
    }
    a.healthy = false;
    a.oauth = false;
    a.pending = false;
    a.resource = None;
    a.connection = "MCP đã dừng".into();
    invalidate(a);
}
fn save_config(a: &mut App) -> Result<(), String> {
    let value = if a.public_url.trim().is_empty() {
        String::new()
    } else {
        tunnel::canonical_url(&a.public_url)?
    };
    a.public_url = value.clone();
    a.config.set_url(value);
    a.config.port = a.port.clone();
    a.config.work = a.work.clone();
    a.config.font = a.font.clone();
    a.config.backend = a.backend.clone();
    a.config.save(&a.root)
}
fn retry_tunnel(a: &mut App) -> String {
    if a.config.provider == Provider::Quick && !a.public_url.is_empty() {
        a.tunnel.stop();
        return "Quick Tunnel đã có URL; dừng MCP và khởi động lại để cấp URL/audience mới. Không tự đổi URL sau khi đã gắn OAuth.".into();
    }
    a.tunnel.retry(a.config.retry)
}
fn start_tunnel(a: &mut App) -> Result<(), String> {
    if a.child.is_none() || !a.healthy || !a.oauth {
        return Err("Cần MCP do GUI quản lý đang chạy và đã xác minh chế độ OAuth.".into());
    }
    if a.pending {
        if a.config.provider == Provider::Cloudflare
            || a.binding.is_none()
            || !a.public_url.is_empty()
        {
            return Err(
                "OAuth đang chờ URL; chỉ cho phép Ngrok hoặc Cloudflare Quick tự khám phá.".into(),
            );
        }
    } else {
        if a.config.provider == Provider::Quick {
            return Err(
                "Quick Tunnel đổi URL; dừng và khởi động lại MCP trước khi tạo tunnel mới.".into(),
            );
        }
        let expected = tunnel::canonical_url(&a.public_url)?;
        if a.resource.as_deref() != Some(expected.as_str()) {
            return Err(
                "OAuth audience khác Public URL; dừng MCP, sửa cấu hình rồi khởi động lại.".into(),
            );
        }
    }
    let port = a
        .port
        .parse::<u16>()
        .map_err(|_| "Port không hợp lệ".to_owned())?;
    a.tunnel
        .start(&a.root, a.config.provider, port, &a.public_url)?;
    invalidate(a);
    a.notice = format!("Đã khởi động {}; đang xác minh HTTPS.", a.config.provider);
    a.error = false;
    Ok(())
}
fn main() -> iced::Result {
    let u = professional::ui();
    iced::application(
        || {
            let mut app = App::default();
            app.refresh_icons();
            let initial = Task::batch([
                scan_job(&mut app),
                queue_job(&mut app),
                iced::system::theme().map(|mode| Message::Interface(ui::Event::System(mode))),
            ]);
            (app, initial)
        },
        update,
        ui::view,
    )
    .title("AI Book Translator")
    .theme(|a: &App| a.visual().theme())
    .subscription(subscription)
    .window(iced::window::Settings {
        size: iced::Size::new(u.window_width as f32, u.window_height as f32),
        min_size: Some(iced::Size::new(
            u.min_window_width as f32,
            u.min_window_height as f32,
        )),
        ..Default::default()
    })
    .run()
}
fn subscription(_: &App) -> Subscription<Message> {
    use keyboard::{key::Named, Key};
    Subscription::batch([
        iced::system::theme_changes().map(|mode| Message::Interface(ui::Event::System(mode))),
        iced::window::resize_events()
            .map(|(_, size)| Message::Interface(ui::Event::Width(size.width))),
        iced::time::every(Duration::from_secs(3)).map(|_| Message::Tick),
        keyboard::listen().filter_map(|event| {
            let keyboard::Event::KeyPressed {
                key,
                modifiers: mods,
                ..
            } = event
            else {
                return None;
            };
            match key {
                Key::Named(Named::Escape) => Some(Message::Interface(ui::Event::Close)),
                Key::Named(Named::Tab) if !mods.control() && !mods.alt() => {
                    Some(Message::TabPressed(mods.shift()))
                }
                Key::Named(Named::F1) => Some(Message::Navigate(Page::Help)),
                Key::Named(Named::F5) => Some(Message::Refresh),
                Key::Character(c)
                    if mods.control() && !mods.alt() && c.eq_ignore_ascii_case("k") =>
                {
                    Some(Message::FocusCommand)
                }
                Key::Character(c) if mods.alt() && !mods.control() => c
                    .parse::<usize>()
                    .ok()
                    .and_then(|n| n.checked_sub(1))
                    .and_then(|n| ui::PAGES.get(n))
                    .map(|(page, _)| Message::Navigate(*page)),
                _ => None,
            }
        }),
    ])
}
fn run_job(a: &mut App, op: &str) -> Task<Message> {
    if a.busy {
        return Task::none();
    }
    a.busy = true;
    let root = a.root.clone();
    let backend = a.backend.clone();
    let work = a.work.clone();
    let source = a.source.clone();
    let font = a.font.clone();
    let op = op.to_owned();
    Task::perform(
        async move {
            tokio::task::spawn_blocking(move || -> Result<Progress, String> {
                let call = |operation: &str| {
                    let mut c = backend_command(&root, &backend)?;
                    c.arg("--work").arg(resolve(&root, &work)).arg(operation);
                    if operation == "init" {
                        c.arg("--input")
                            .arg(resolve(&root, &source))
                            .arg("--font")
                            .arg(resolve(&root, &font));
                        let glossary = root.join("glossary.example.txt");
                        if glossary.is_file() {
                            c.arg("--glossary").arg(glossary);
                        }
                    }
                    c.output().map_err(|e| {
                        format!(
                            "Cannot run {} in {}: {e}",
                            resolve(&root, &backend).display(),
                            root.display()
                        )
                    })
                };
                if op != "status" {
                    let o = call(&op)?;
                    if !o.status.success() {
                        return Err(String::from_utf8_lossy(&o.stderr).into_owned());
                    }
                }
                let o = call("status")?;
                if !o.status.success() {
                    return Err(String::from_utf8_lossy(&o.stderr).into_owned());
                }
                serde_json::from_slice(&o.stdout).map_err(|e| e.to_string())
            })
            .await
            .map_err(|e| e.to_string())
            .and_then(|r| r)
        },
        Message::Done,
    )
}
fn library_parent(a: &App) -> PathBuf {
    if a.work.trim().is_empty() {
        return a.root.join("work");
    }
    resolve(&a.root, &a.work)
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| a.root.join("work"))
}
fn sync_library(a: &mut App) {
    let parent = library_parent(a);
    if a.catalog.parent != parent {
        a.catalog.set_parent(parent);
        a.reader.clear_library();
        a.books.clear();
        a.jobs.clear();
        a.queue_error = None;
        a.queue_page = 0;
    }
}
fn scan_job(a: &mut App) -> Task<Message> {
    sync_library(a);
    if a.catalog.scanning || a.catalog.importing {
        return Task::none();
    }
    a.catalog.scanning = true;
    a.last_scan = Some(Instant::now());
    let parent = a.catalog.parent.clone();
    let generation = a.catalog.generation;
    let p = parent.clone();
    Task::perform(
        async move {
            tokio::task::spawn_blocking(move || catalog::scan(&p))
                .await
                .map_err(|e| e.to_string())
                .and_then(|r| r)
        },
        move |r| Message::CatalogScanned(parent.clone(), generation, r),
    )
}
fn cover_job(a: &mut App) -> Task<Message> {
    if a.catalog.cover_busy
        || a.page != Page::Setup
        || a.catalog.items.iter().all(|entry| entry.cover.is_some())
    {
        return Task::none();
    }
    let featured = ui::featured(a);
    let requests: Vec<_> = featured
        .into_iter()
        .chain(
            a.catalog
                .page_view()
                .entries
                .into_iter()
                .filter(|e| featured.is_none_or(|f| f.key != e.key)),
        )
        .filter(|e| e.cover.is_none() && !a.catalog.cover_errors.contains_key(&e.key))
        .take(3)
        .map(|e| (e.key.clone(), e.directory.clone()))
        .collect();
    if requests.is_empty() {
        return Task::none();
    }
    a.catalog.cover_busy = true;
    let parent = a.catalog.parent.clone();
    let root = a.root.clone();
    let backend = a.backend.clone();
    let failed_keys: Vec<_> = requests.iter().map(|(k, _)| k.clone()).collect();
    Task::perform(
        async move {
            match tokio::task::spawn_blocking(move || {
                catalog::render_covers(&root, &backend, requests)
            })
            .await
            {
                Ok(v) => v,
                Err(e) => failed_keys
                    .into_iter()
                    .map(|k| (k, Err(format!("Cover task: {e}"))))
                    .collect(),
            }
        },
        move |r| Message::CoversRendered(parent.clone(), r),
    )
}
fn open_book_path(path: &Path) -> Result<(), String> {
    let root = path.parent().ok_or_else(|| "Invalid PDF path".to_owned())?;
    let name = path
        .file_name()
        .and_then(|v| v.to_str())
        .ok_or_else(|| "Invalid PDF filename".to_owned())?;
    security_core::checked_file(root, name, false).map_err(|e| e.to_string())?;
    let mut cmd = Command::new(if cfg!(windows) {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    });
    security_core::strip_secrets(&mut cmd);
    let result = cmd.arg(path).spawn();
    result.map(|_| ()).map_err(|e| e.to_string())
}
fn sample_host(a: &mut App) -> Task<Message> {
    if a.host_sampling || a.page != Page::Dashboard {
        return Task::none();
    }
    a.host_sampling = true;
    Task::perform(
        async {
            tokio::task::spawn_blocking(ai_book_translator::deployment::host_sample)
                .await
                .map_err(|e| e.to_string())
        },
        Message::HostSample,
    )
}
fn update(a: &mut App, m: Message) -> Task<Message> {
    let task = dispatch(a, m);
    a.refresh_icons();
    task
}

fn dispatch(a: &mut App, m: Message) -> Task<Message> {
    match m {
        Message::Interface(event) => return ui::interact(a, event),
        Message::HostSample(result) => {
            a.host_sampling = false;
            a.host_sample = result.ok();
        }
        Message::Workspace(m) => {
            let scroll = matches!(
                m,
                workspace::Message::Open(_)
                    | workspace::Message::Select(_)
                    | workspace::Message::Offset(_)
            );
            if scroll {
                a.reader.close();
            }
            let task = workspace::update(a, m);
            return if scroll {
                Task::batch([ui::to_top(), task])
            } else {
                task
            };
        }
        Message::CatalogScanned(parent, generation, result) => {
            a.catalog.scanning = false;
            if parent != library_parent(a)
                || generation != a.catalog.generation
                || a.catalog.importing
            {
                return scan_job(a);
            }
            match result {
                Ok(items) => {
                    a.books = items.iter().map(|e| e.key.clone()).collect();
                    if !a.busy || a.worker.is_some() {
                        let work = resolve(&a.root, &a.work);
                        a.progress = items
                            .iter()
                            .find(|e| {
                                e.directory == work || e.directory.file_name() == work.file_name()
                            })
                            .and_then(|e| e.progress.as_ref().ok())
                            .cloned();
                    }
                    a.catalog.accept_scan(items);
                }
                Err(e) => a.catalog.scan_error = Some(e),
            }
            return cover_job(a);
        }
        Message::CoversRendered(parent, results) => {
            a.catalog.cover_busy = false;
            if parent == a.catalog.parent {
                for (key, result) in results {
                    match result {
                        Ok(path) => {
                            if let Some(entry) = a.catalog.items.iter_mut().find(|e| e.key == key) {
                                entry.cover = Some(path);
                            }
                            a.catalog.cover_errors.remove(&key);
                        }
                        Err(e) => {
                            a.catalog.cover_errors.insert(key, e);
                        }
                    }
                }
            }
            return cover_job(a);
        }
        Message::CatalogQuery(query) => {
            a.catalog.query = query;
            a.catalog.page = 0;
            return cover_job(a);
        }
        Message::CatalogFilter(filter) => {
            a.catalog.filter = filter;
            a.catalog.page = 0;
            return cover_job(a);
        }
        Message::CatalogPage(page) => {
            a.catalog.page = page;
            a.catalog.clamp_page();
            return cover_job(a);
        }
        Message::SelectCatalog(key, value) => {
            if a.catalog.items.iter().any(|e| e.key == key) {
                if value {
                    a.catalog.selected.insert(key);
                } else {
                    a.catalog.selected.remove(&key);
                }
                if a.reader.close_details() {
                    return update(a, Message::Navigate(Page::Setup));
                }
            }
        }
        Message::SelectAllCatalog => a.catalog.select_filtered(),
        Message::ClearCatalogSelection => {
            a.catalog.selected.clear();
            a.reader.picking = false;
        }
        Message::RetryCovers => {
            a.catalog.cover_errors.clear();
            return cover_job(a);
        }
        Message::PickMany => {
            if !ui::Available::new(a).edit_book {
                return Task::none();
            }
            if a.work.trim().is_empty() {
                a.error = true;
                a.notice = "Cần đường dẫn checkpoint hoặc work/book.".into();
                return Task::none();
            }
            sync_library(a);
            a.catalog.importing = true;
            a.catalog.generation = a.catalog.generation.wrapping_add(1);
            a.busy = true;
            return Task::perform(
                async {
                    rfd::AsyncFileDialog::new()
                        .add_filter("PDF", &["pdf"])
                        .pick_files()
                        .await
                        .unwrap_or_default()
                        .into_iter()
                        .map(|p| p.path().to_path_buf())
                        .collect::<Vec<_>>()
                },
                Message::PickedMany,
            );
        }
        Message::PickedMany(files) => {
            if !a.catalog.importing {
                return Task::none();
            }
            if files.is_empty() {
                a.catalog.importing = false;
                a.busy = false;
                return scan_job(a);
            }
            let root = a.root.clone();
            let parent = a.catalog.parent.clone();
            let backend = a.backend.clone();
            let font = resolve(&root, &a.font);
            a.catalog.import_summary = format!("Đang đăng ký {} PDF…", files.len());
            a.catalog.import_errors.clear();
            return Task::perform(
                async move {
                    tokio::task::spawn_blocking(move || {
                        catalog::import_many(&root, &parent, &backend, &font, files)
                    })
                    .await
                    .map_err(|e| e.to_string())
                    .and_then(|r| r)
                },
                Message::Imported,
            );
        }
        Message::Imported(result) => {
            a.catalog.importing = false;
            a.busy = false;
            match result {
                Ok(report) => {
                    a.catalog.import_summary = format!(
                        "Đã thêm: {} · Đã có: {} · Lỗi: {}",
                        report.added.len(),
                        report.existing.len(),
                        report.errors.len()
                    );
                    a.catalog.import_errors = report.errors;
                    a.error = !a.catalog.import_errors.is_empty();
                    a.notice = a.catalog.import_summary.clone();
                    let keys: Vec<_> = report.added.into_iter().chain(report.existing).collect();
                    if let Some(key) = keys.first() {
                        a.work = a.catalog.parent.join(key).display().to_string();
                        a.progress = None;
                    }
                    a.catalog.selected.extend(keys);
                }
                Err(e) => {
                    a.error = true;
                    a.notice = e.clone();
                    a.catalog.import_summary = "Không thể đăng ký PDF".into();
                    a.catalog.import_errors = vec![e];
                }
            }
            return scan_job(a);
        }
        Message::OpenDocumentIndex(key) => {
            if let Some(e) = a.catalog.items.iter().find(|e| e.key == key) {
                if let Err(e) = open_book_path(&e.directory.join("document.json")) {
                    a.error = true;
                    a.notice = e;
                }
            }
        }
        Message::OpenBook(key, translated) => {
            if let Some(e) = a.catalog.items.iter().find(|e| e.key == key) {
                if let Err(e) = open_book_path(&e.pdf(translated)) {
                    a.error = true;
                    a.notice = e;
                }
            }
        }
        Message::CopySelected => {
            let keys: Vec<_> = a
                .catalog
                .items
                .iter()
                .filter(|e| a.catalog.selected.contains(&e.key))
                .map(|e| e.key.clone())
                .collect();
            if !keys.is_empty() {
                return iced::clipboard::write(format!("Sử dụng MCP AI Book Translator. Chỉ xử lý các book_key trong danh sách JSON sau: {}. Gọi list_books và kiểm tra từng checkpoint. Gọi get_next_chunks với limit=1, lưu ngay bằng lease_token tương ứng. Dịch đầy đủ từng khối, lưu ngay và chỉ build_pdf khi sách đã hoàn thành. Tiếp tục sách kế tiếp; không ghi đè bản dịch đã lưu.",serde_json::to_string(&keys).unwrap_or_default()));
            }
        }
        Message::StartSelected => {
            if !ui::Available::new(a).batch_worker {
                return Task::none();
            }
            let keys = a.catalog.ready_selection().cloned().collect();
            return enqueue_job(a, keys);
        }
        Message::CommandInput(s) => a.command = s,
        Message::FocusCommand => return ui::interact(a, ui::Event::Commands),
        Message::TabPressed(shift) => {
            return if shift {
                operation::focus_previous()
            } else {
                operation::focus_next()
            }
        }
        Message::RunCommand => match ui::PAGES
            .iter()
            .find(|(_, label)| label.to_lowercase() == a.command.trim().to_lowercase())
            .map(|(p, _)| Ok(Message::Navigate(*p)))
            .unwrap_or_else(|| commands::resolve(a, &a.command))
        {
            Ok(message) => {
                a.command.clear();
                a.reader.close();
                return update(a, message);
            }
            Err(e) => {
                a.error = true;
                a.notice = e;
            }
        },
        action @ (Message::EditRadius(_) | Message::EditGap(_)) => {
            if let Design::Custom(mut t) = a.design {
                let old = t;
                match action {
                    Message::EditRadius(v) => t.card_radius = v,
                    Message::EditGap(v) => t.gap = v,
                    _ => {}
                }
                if let Ok(t) = t.validate() {
                    let next: Vec<_> = a
                        .themes
                        .iter()
                        .map(|v| if *v == old { t } else { *v })
                        .collect();
                    match runtime_design::save_registry(&a.root, &next) {
                        Ok(()) => {
                            a.themes = next;
                            a.design = Design::Custom(t);
                            if let Err(e) = a.design.save(&a.root) {
                                a.notice = e;
                                a.error = true;
                            }
                        }
                        Err(e) => {
                            a.notice = e;
                            a.error = true;
                        }
                    }
                }
            }
        }
        action @ (Message::ReverseLayout | Message::ResetLayout) => {
            let mut next = a.layout.clone();
            if matches!(action, Message::ReverseLayout) {
                next.sections.reverse();
            } else {
                next = Layout::default();
            }
            match serde_json::to_vec_pretty(&next)
                .map_err(|e| e.to_string())
                .and_then(|v| {
                    std::fs::write(a.root.join("dashboard-layout.json"), v)
                        .map_err(|e| e.to_string())
                }) {
                Ok(()) => {
                    a.layout = next;
                    a.notice = "Dashboard layout saved".into();
                }
                Err(e) => {
                    a.error = true;
                    a.notice = e;
                }
            }
        }
        Message::CloudConsent(v) => {
            if a.worker.is_none() && !a.busy {
                a.cloud_consent = v;
            }
        }
        Message::RemoteConsent(v) => {
            if a.worker.is_none() && !a.busy {
                a.remote_consent = v;
            }
        }
        Message::ChooseEngine(v) => {
            if a.worker.is_none() && !a.busy {
                a.engine.engine = v;
                a.engine.model.clear();
                a.cloud_consent = false;
                a.remote_consent = false;
            }
        }
        Message::Model(v) => {
            if a.worker.is_none() && !a.busy {
                a.engine.model = v;
                a.cloud_consent = false;
            }
        }
        Message::LocalUrl(v) => {
            if a.worker.is_none() && !a.busy {
                a.engine.local_url = v;
                a.remote_consent = false;
            }
        }
        Message::ChunkLimit(v) => {
            if a.worker.is_none() && !a.busy {
                a.engine.max_chunks = v;
            }
        }
        Message::SaveEngine => match a.engine.save(&a.root) {
            Ok(()) => {
                a.notice = "Đã lưu cấu hình AI. Khóa API được quản lý riêng.".into();
                a.error = false;
            }
            Err(e) => {
                a.notice = e;
                a.error = true;
            }
        },
        Message::StartTranslation => {
            if !ui::Available::new(a).start_worker {
                return Task::none();
            }
            if let Some(key) = resolve(&a.root, &a.work)
                .file_name()
                .and_then(|p| p.to_str())
                .map(str::to_owned)
            {
                return enqueue_job(a, vec![key]);
            }
        }
        Message::UseJobSettings(id) => {
            if !a.busy && a.worker.is_none() && a.child.is_none() {
                if let Some(j) = a.jobs.iter().find(|j| j.id == id) {
                    let e = match j.spec.engine.as_str() {
                        "ollama" => Engine::Ollama,
                        "openai" => Engine::Openai,
                        "gemini" => Engine::Gemini,
                        "claude" => Engine::Claude,
                        _ => return Task::none(),
                    };
                    a.engine.engine = e;
                    a.engine.model = j.spec.model.clone();
                    if e == Engine::Ollama {
                        a.engine.local_url = j.spec.local_url.clone();
                    }
                    a.engine.max_chunks =
                        j.spec.max_chunks.map(|n| n.to_string()).unwrap_or_default();
                    a.engine.max_requests = j
                        .spec
                        .max_requests
                        .map(|n| n.to_string())
                        .unwrap_or_default();
                    a.cloud_consent = false;
                    a.remote_consent = false;
                    a.notice="Đã lấy cấu hình job; xác nhận quyền gửi dữ liệu nếu cần rồi chạy hàng đợi. Ngân sách job gốc không thay đổi.".into();
                    return update(a, Message::Navigate(Page::Engine));
                }
            }
        }
        Message::StartQueue => match start_worker(a) {
            Ok(()) => {
                a.error = false;
                a.notice="Scheduler đang xử lý các công việc khớp provider, model và endpoint hiện tại. Xem Hàng đợi.".into();
            }
            Err(e) => {
                a.error = true;
                a.notice = e;
            }
        },
        Message::StopTranslation => return queue_control_job(a, None),
        Message::QueueControl(id, c) => return queue_control_job(a, Some((id, c))),
        Message::QueuePage(p) => a.queue_page = p.min(a.jobs.len().saturating_sub(1) / 20),
        Message::RequestLimit(v) => {
            if a.worker.is_none() && !a.busy {
                a.engine.max_requests = v;
            }
        }
        Message::QueueScanned(parent, r) => {
            a.queue_loading = false;
            if parent == library_parent(a) {
                match r {
                    Ok(v) => {
                        a.jobs = v;
                        a.queue_error = None;
                        a.queue_page = a.queue_page.min(a.jobs.len().saturating_sub(1) / 20);
                    }
                    Err(e) => a.queue_error = Some(e),
                }
            }
        }
        Message::QueueWritten(r, start) => {
            a.busy = false;
            match r {
                Ok(msg) => {
                    a.error = false;
                    a.notice = msg;
                    if start {
                        a.reader.close();
                        a.page = Page::Jobs;
                        a.queue_page = 0;
                        if let Err(e) = start_worker(a) {
                            a.error = true;
                            a.notice = format!("Hàng đợi đã lưu; chưa khởi chạy: {e}");
                        }
                    }
                }
                Err(e) => {
                    a.error = true;
                    a.notice = e;
                }
            }
            return queue_job(a);
        }
        Message::Change(f, v) => {
            if a.worker.is_some()
                || a.busy
                || (a.child.is_some() && !matches!(f, Field::Source | Field::Font | Field::Work))
            {
                return Task::none();
            }
            match f {
                Field::Source => a.source = v,
                Field::Work => {
                    if a.child.is_some()
                        && resolve(&a.root, &v).parent() != resolve(&a.root, &a.work).parent()
                    {
                        a.notice = "Dừng MCP trước khi đổi thư viện.".into();
                        return Task::none();
                    }
                    a.work = v;
                    a.progress = None;
                    return scan_job(a);
                }
                Field::Font => a.font = v,
                Field::Backend => a.backend = v,
                Field::Port => {
                    a.port = v;
                    invalidate(a);
                }
                Field::PublicUrl => a.public_url = v,
            }
        }
        Message::Navigate(p) => {
            a.reader.close();
            a.command.clear();
            a.page = p;
            if p == Page::Workspace && !a.workspace.opened() {
                if let Some(entry) = ui::featured(a) {
                    return update(
                        a,
                        Message::Workspace(workspace::Message::Open(entry.key.clone())),
                    );
                }
            }
            let scroll = operation::snap_to(ui::SCROLL_ID, operation::RelativeOffset::START);
            return if p == Page::Setup {
                Task::batch([scroll, scan_job(a), cover_job(a), queue_job(a)])
            } else if p == Page::Jobs {
                Task::batch([scroll, scan_job(a), queue_job(a)])
            } else {
                scroll
            };
        }
        Message::ChangeDesign(d) => match d.save(&a.root) {
            Ok(()) => {
                a.design = d;
                a.notice = format!("Đã áp dụng giao diện {d}");
                a.error = false;
            }
            Err(e) => {
                a.notice = format!("Không lưu được giao diện: {e}");
                a.error = true;
            }
        },
        Message::ImportTheme => {
            return Task::perform(
                async {
                    let file = rfd::AsyncFileDialog::new()
                        .add_filter("Runtime design", &["json", "md"])
                        .pick_file()
                        .await?;
                    let path = file.path().to_path_buf();
                    Some(
                        tokio::task::spawn_blocking(move || runtime_design::import(&path))
                            .await
                            .map_err(|e| e.to_string())
                            .and_then(|r| r),
                    )
                },
                |result| {
                    Message::ThemeImported(
                        result.unwrap_or_else(|| Err("Đã hủy chọn theme".into())),
                    )
                },
            )
        }
        Message::ThemeImported(result) => match result
            .and_then(|t| runtime_design::register(&a.root, &a.themes, t).map(|r| (t, r)))
        {
            Ok((t, r)) => {
                a.themes = r;
                return update(a, Message::ChangeDesign(Design::Custom(t)));
            }
            Err(e) => {
                a.error = true;
                a.notice = e;
            }
        },
        Message::ExportTheme => {
            if let Some(t) = match a.design {
                Design::Custom(t) => Some(t),
                Design::Professional => Some(a.reader.palette()),
                _ => None,
            } {
                return Task::perform(
                    async move {
                        let Some(file) = rfd::AsyncFileDialog::new()
                            .add_filter("JSON", &["json"])
                            .set_file_name("theme.json")
                            .save_file()
                            .await
                        else {
                            return Err("Đã hủy xuất theme".into());
                        };
                        let path = file.path().to_path_buf();
                        tokio::task::spawn_blocking(move || t.export(&path))
                            .await
                            .map_err(|e| e.to_string())
                            .and_then(|r| r)
                    },
                    Message::ThemeExported,
                );
            }
        }
        Message::ThemeExported(result) => match result {
            Ok(()) => {
                a.error = false;
                a.notice = "Đã xuất theme JSON".into();
            }
            Err(e) => {
                a.error = true;
                a.notice = e;
            }
        },
        Message::RemoveTheme => {
            if let Design::Custom(t) = a.design {
                let next: Vec<_> = a.themes.iter().copied().filter(|v| *v != t).collect();
                match runtime_design::save_registry(&a.root, &next) {
                    Ok(()) => {
                        a.themes = next;
                        a.design = Design::Professional;
                        match a.design.save(&a.root) {
                            Ok(()) => {
                                a.error = false;
                                a.notice = "Đã xóa theme và trở về Translator Professional".into();
                            }
                            Err(e) => {
                                a.error = true;
                                a.notice =
                                    format!("Theme đã xóa nhưng không lưu được appearance: {e}");
                            }
                        }
                    }
                    Err(e) => {
                        a.error = true;
                        a.notice = e;
                    }
                }
            }
        }
        Message::Pick(f) => {
            return Task::perform(
                async move {
                    let p = match f {
                        Field::Work => rfd::AsyncFileDialog::new().pick_folder().await,
                        Field::Source => {
                            rfd::AsyncFileDialog::new()
                                .add_filter("PDF", &["pdf"])
                                .pick_file()
                                .await
                        }
                        Field::Font => {
                            rfd::AsyncFileDialog::new()
                                .add_filter("Font", &["ttf"])
                                .pick_file()
                                .await
                        }
                        _ => rfd::AsyncFileDialog::new().pick_file().await,
                    };
                    (f, p.map(|p| p.path().to_path_buf()))
                },
                |(f, p)| Message::Picked(f, p),
            )
        }
        Message::Picked(f, Some(p)) => {
            return update(a, Message::Change(f, p.display().to_string()))
        }
        Message::Picked(_, None) => {}
        Message::Provider(p) => {
            if a.child.is_some() || a.tunnel.active() {
                a.notice =
                    "Dừng MCP và tunnel trước khi đổi provider (OAuth audience thay đổi).".into();
                return Task::none();
            }
            a.config.set_url(a.public_url.clone());
            a.config.provider = p;
            a.public_url = a.config.url().to_owned();
            invalidate(a);
            a.notice = format!("Đã chọn {p}. Kiểm tra URL và khởi động MCP lại.");
        }
        Message::Retry(v) => {
            a.config.retry = v;
            if !v && a.tunnel.retry_at.take().is_some() {
                a.notice = "Đã hủy retry tự động.".into();
                invalidate(a);
            }
        }
        Message::SaveConfig => match save_config(a) {
            Ok(()) => {
                a.error = false;
                a.notice = "Đã lưu cấu hình (không lưu token/secret).".into();
            }
            Err(e) => {
                a.error = true;
                a.notice = e;
            }
        },
        Message::Init => {
            if a.worker.is_some() {
                return Task::none();
            }
            return run_job(a, "init");
        }
        Message::Refresh => {
            let scan = scan_job(a);
            let jobs = queue_job(a);
            if a.worker.is_some() {
                return Task::batch([scan, jobs, health_job(a)]);
            }
            if !resolve(&a.root, &a.work).join("config.json").is_file() {
                a.progress = None;
                a.notice = "Chưa đăng ký sách; MCP vẫn có thể hoạt động.".into();
                a.error = false;
                return Task::batch([scan, jobs, health_job(a)]);
            }
            return Task::batch([scan, jobs, run_job(a, "status"), health_job(a)]);
        }
        Message::Build => {
            if a.worker.is_none()
                && a.progress
                    .as_ref()
                    .is_some_and(|p| p.remaining == 0 && p.total > 0)
            {
                return run_job(a, "build");
            }
        }
        Message::Done(r) => {
            a.busy = false;
            match r {
                Ok(p) => {
                    a.progress = Some(p);
                    a.error = false;
                    if !a.tunnel.active()
                        && a.worker.is_none()
                        && !a.notice.starts_with("Translation")
                    {
                        a.notice = "Đã đồng bộ checkpoint SQLite.".into();
                    }
                }
                Err(e) => {
                    a.progress = None;
                    a.error = true;
                    a.notice = e;
                }
            }
        }
        Message::Start => {
            if a.worker.is_none() && a.child.is_none() && !a.busy {
                let Ok(port) = a.port.parse::<u16>() else {
                    a.error = true;
                    a.notice = "Port không hợp lệ".into();
                    return Task::none();
                };
                if port == 0
                    || std::net::TcpStream::connect_timeout(
                        &std::net::SocketAddr::from(([127, 0, 0, 1], port)),
                        Duration::from_millis(150),
                    )
                    .is_ok()
                {
                    a.error = true;
                    a.notice = "Port không hợp lệ hoặc đang được sử dụng.".into();
                    return Task::none();
                }
                let result = (|| -> Result<Child, String> {
                    let mut command = backend_command(&a.root, &a.backend)?;
                    let work = resolve(&a.root, &a.work);
                    let log_dir = a.root.join("logs");
                    std::fs::create_dir_all(&log_dir).map_err(|e| e.to_string())?;
                    command
                        .env_remove("BOOK_OAUTH_RESOURCE_FILE")
                        .env_remove("TUNNEL_TOKEN")
                        .env_remove("NGROK_AUTHTOKEN");
                    if std::env::var("BOOK_AUTH_MODE").ok().as_deref() == Some("oauth") {
                        if let Some(value) = std::env::var_os("BOOK_OAUTH_CLIENT_SECRET") {
                            command.env("BOOK_OAUTH_CLIENT_SECRET", value);
                        }
                        if a.config.provider == Provider::Quick
                            || (a.public_url.trim().is_empty()
                                && a.config.provider == Provider::Ngrok)
                        {
                            if a.config.provider == Provider::Quick {
                                a.public_url.clear();
                            }
                            let nonce = SystemTime::now()
                                .duration_since(UNIX_EPOCH)
                                .map_err(|e| e.to_string())?
                                .as_nanos();
                            let path = log_dir
                                .join(format!("oauth-resource-{}-{nonce}.txt", std::process::id()));
                            std::fs::OpenOptions::new()
                                .write(true)
                                .create_new(true)
                                .open(&path)
                                .map_err(|e| e.to_string())?;
                            command
                                .env_remove("BOOK_PUBLIC_URL")
                                .env("BOOK_OAUTH_RESOURCE_FILE", &path);
                            a.binding = Some(path);
                        } else {
                            let u = tunnel::canonical_url(&a.public_url)?;
                            a.public_url = u.clone();
                            command.env("BOOK_PUBLIC_URL", u);
                        }
                    }
                    let log = std::fs::OpenOptions::new()
                        .create(true)
                        .append(true)
                        .open(log_dir.join("mcp.log"))
                        .map_err(|e| e.to_string())?;
                    let err = log.try_clone().map_err(|e| e.to_string())?;
                    command
                        .arg("--work")
                        .arg(&work)
                        .args(["serve", "--port", &a.port])
                        .stdout(Stdio::from(log))
                        .stderr(Stdio::from(err))
                        .spawn()
                        .map_err(|e| {
                            format!(
                                "Cannot start {}: {e}",
                                resolve(&a.root, &a.backend).display()
                            )
                        })
                })();
                match result {
                    Ok(c) => {
                        a.child = Some(c);
                        a.healthy = false;
                        a.oauth = false;
                        a.error = false;
                        invalidate(a);
                        a.notice = "MCP đang khởi động. Xem trạng thái kiểm tra kết nối.".into();
                        return health_job(a);
                    }
                    Err(e) => {
                        stop_all(a);
                        a.error = true;
                        a.notice = e;
                    }
                }
            }
        }
        Message::Stop => {
            stop_all(a);
            a.notice = "MCP và tunnel đã dừng. Checkpoint vẫn được lưu.".into();
        }
        Message::Tick => {
            if let Some(c) = a.worker.as_mut() {
                match c.try_wait() {
                    Ok(Some(status)) => {
                        a.worker = None;
                        a.error = !status.success();
                        a.notice=format!("Scheduler đã thoát: {status}. Xem trạng thái từng job và logs/translation.log; checkpoint được giữ.");
                    }
                    Err(e) => {
                        a.error = true;
                        a.notice = e.to_string();
                        stop_worker(a);
                    }
                    _ => {}
                }
            }
            let fast = a.worker.is_some() || a.child.is_some() || a.page == Page::Jobs;
            let interval = Duration::from_secs(if fast { 3 } else { 15 });
            let due = a.last_scan.is_none_or(|t| t.elapsed() >= interval);
            let monitor = sample_host(a);
            let scan = if due {
                Task::batch([scan_job(a), queue_job(a), monitor])
            } else {
                monitor
            };
            if let Some(c) = a.child.as_mut() {
                match c.try_wait() {
                    Ok(Some(s)) => {
                        stop_all(a);
                        a.error = true;
                        a.notice = format!("MCP thoát: {s}. Xem logs/mcp.log.");
                        return scan;
                    }
                    Err(e) => {
                        stop_all(a);
                        a.error = true;
                        a.notice = e.to_string();
                        return scan;
                    }
                    _ => {}
                }
            }
            if a.tunnel.child.is_some() {
                let limited = a.tunnel.log_429(&a.root);
                let exited = match a.tunnel.child.as_mut().unwrap().try_wait() {
                    Ok(v) => v.is_some(),
                    Err(_) => true,
                };
                let timeout = !a.tunnel.verified
                    && a.tunnel
                        .started
                        .is_some_and(|t| t.elapsed() > Duration::from_secs(60));
                if limited || exited || timeout {
                    let reason = if limited {
                        "HTTP 429 / rate limit"
                    } else if exited {
                        "Tiến trình tunnel thoát"
                    } else {
                        "Timeout xác minh HTTPS"
                    };
                    let retry = retry_tunnel(a);
                    a.notice = format!("{reason}. {retry}");
                    a.error = true;
                    invalidate(a);
                }
            }
            if a.tunnel.retry_at.is_some_and(|t| Instant::now() >= t) {
                a.tunnel.retry_at = None;
                if let Err(e) = start_tunnel(a) {
                    let retry = retry_tunnel(a);
                    a.notice = format!("{e}. {retry}");
                    a.error = true;
                }
            }
            let probe = if a
                .last_probe
                .is_none_or(|t| t.elapsed() >= Duration::from_secs(12))
            {
                health_job(a)
            } else {
                Task::none()
            };
            return Task::batch([scan, probe]);
        }
        Message::OpenPdf => {
            let p = resolve(&a.root, &a.work).join("book_vi.pdf");
            if let Err(e) = open_book_path(&p) {
                a.error = true;
                a.notice = e;
            }
        }
        Message::SelectBook(key) => {
            if a.worker.is_none() && !a.busy && a.books.contains(&key) {
                let w = resolve(&a.root, &a.work);
                if let Some(parent) = w.parent() {
                    a.work = parent.join(key).display().to_string();
                    a.progress = None;
                    return update(a, Message::Refresh);
                }
            }
        }
        Message::CopyPublic => {
            if a.tunnel.verified {
                return iced::clipboard::write(a.public_url.clone());
            }
        }
        Message::StartTunnel => {
            if !a.tunnel.active() {
                a.tunnel.attempt = 0;
                if let Err(e) = start_tunnel(a) {
                    a.error = true;
                    a.notice = e;
                } else {
                    return health_job(a);
                }
            }
        }
        Message::StopTunnel => {
            a.tunnel.stop();
            a.tunnel.attempt = 0;
            invalidate(a);
            a.connection = "Tunnel đã dừng".into();
            a.notice = "Tunnel đã dừng; retry đã hủy.".into();
        }
        Message::CopyMcp => {
            return iced::clipboard::write(format!("http://127.0.0.1:{}/mcp", a.port));
        }
        Message::TestMcp => return health_job(a),
        Message::Health(epoch, p) => {
            if epoch != a.epoch {
                return Task::none();
            }
            a.probe_busy = false;
            a.healthy = p.local;
            a.oauth = p.oauth;
            a.pending = p.pending;
            a.resource = p.resource.clone();
            a.connection = p.detail.clone();
            if a.tunnel.child.is_some() {
                if !p.local || !p.oauth {
                    a.tunnel.stop();
                    a.error = true;
                    a.notice = "Mất xác nhận OAuth local; đã dừng tunnel để bảo vệ dữ liệu.".into();
                    invalidate(a);
                    return Task::none();
                }
                if p.limited {
                    let retry = retry_tunnel(a);
                    a.notice = format!("{}. {retry}", p.detail);
                    a.error = true;
                    invalidate(a);
                    return Task::none();
                }
                if p.pending && a.config.provider != Provider::Cloudflare && a.public_url.is_empty()
                {
                    if let (Some(url), Some(path)) = (p.discovered, a.binding.as_ref()) {
                        match std::fs::write(path, &url) {
                            Ok(()) => {
                                a.public_url = url;
                                a.config.set_url(a.public_url.clone());
                                a.pending = false;
                                a.connection =
                                    "Đã phát hiện Public URL; đang xác minh OAuth audience.".into();
                                if let Err(e) = save_config(a) {
                                    a.notice = format!("Không lưu được cấu hình: {e}");
                                }
                                invalidate(a);
                                return health_job(a);
                            }
                            Err(e) => {
                                a.tunnel.stop();
                                a.error = true;
                                a.notice = format!("Không thể gắn OAuth resource: {e}");
                                return Task::none();
                            }
                        }
                    }
                }
                if p.public {
                    a.tunnel.verified = true;
                    a.tunnel.attempt = 0;
                    a.error = false;
                } else if a.tunnel.verified {
                    a.tunnel.verified = false;
                    a.tunnel.started = Some(Instant::now());
                }
            }
        }
        Message::CopyInstructions => {
            return iced::clipboard::write(include_str!("../../agent-instructions.md").to_owned());
        }
    }
    Task::none()
}
fn health_job(a: &mut App) -> Task<Message> {
    if a.probe_busy {
        return Task::none();
    }
    let Ok(port) = a.port.parse::<u16>() else {
        return Task::none();
    };
    a.probe_busy = true;
    a.last_probe = Some(Instant::now());
    let epoch = a.epoch;
    let provider = a.config.provider;
    let expected = tunnel::canonical_url(&a.public_url).ok();
    let running = a.tunnel.child.is_some();
    let quick = a.tunnel.discovered.clone();
    Task::perform(
        async move { tunnel::probe(port, provider, expected, running, quick).await },
        move |p| Message::Health(epoch, p),
    )
}
