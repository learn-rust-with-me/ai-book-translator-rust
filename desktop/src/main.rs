mod rawblock;
use iced::{widget::{button, column, container, row, scrollable, text, text_input, Space}, Element, Length, Task, Theme, Subscription};
use rawblock as rb;
use serde::Deserialize;
use std::{path::{Path, PathBuf}, process::{Child, Command, Stdio}, time::Duration};

#[derive(Debug, Clone, Default, Deserialize)]
struct Progress { total: u64, completed: u64, remaining: u64, pdf_ready: bool }
#[derive(Debug, Clone, Copy)]
enum Field { Source, Work, Font, Backend, Port }
#[derive(Debug, Clone, Copy, PartialEq)]
enum Page { Dashboard, Setup, Help }
#[derive(Debug, Clone)]
enum Message { Change(Field,String), Pick(Field), Picked(Field,Option<PathBuf>), Navigate(Page), Init, Refresh, Build, Start, Stop, Tick, Done(Result<Progress,String>), OpenPdf, CopyInstructions, CopyMcp, TestMcp, Health(bool) }
struct App { source:String, work:String, font:String, backend:String, port:String, root:PathBuf, page:Page, progress:Option<Progress>, child:Option<Child>, busy:bool, notice:String, error:bool, healthy:bool }
fn root() -> PathBuf {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    if let Some(path) = std::env::var_os("BOOK_TRANSLATOR_ROOT") {
        return cwd.join(path);
    }
    let exe = std::env::current_exe().ok();
    for start in [Some(cwd.as_path()), exe.as_deref().and_then(Path::parent)].into_iter().flatten() {
        for dir in start.ancestors() {
            if dir.join("Cargo.toml").is_file() && dir.join("desktop/Cargo.toml").is_file() {
                return dir.to_path_buf();
            }
        }
    }
    exe.as_deref().and_then(Path::parent).map(Path::to_path_buf).unwrap_or(cwd)
}
fn resolve(root: &Path, value: &str) -> PathBuf {
    root.join(value.trim().trim_matches('"'))
}
fn backend_command(root: &Path, backend: &str) -> Result<Command, String> {
    if !root.is_dir() { return Err(format!("Invalid project directory: {}. Check BOOK_TRANSLATOR_ROOT.", root.display())); }
    let path = resolve(root, backend);
    if !path.is_file() { return Err(format!("Backend executable not found: {}. Run cargo build --workspace and select the executable in Settings.", path.display())); }
    let mut command = Command::new(&path);
    command.current_dir(root);
    Ok(command)
}
impl Default for App {
    fn default() -> Self {
        let root=root();
        let backend=std::env::current_exe().unwrap_or_else(|_| root.join("target/debug/translator-desktop")).with_file_name(if cfg!(windows){"ai-book-translator.exe"}else{"ai-book-translator"});
        Self { source:String::new(), work:root.join("work/book").display().to_string(), font:if cfg!(windows) {"C:/Windows/Fonts/arial.ttf".into()} else {"/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf".into()}, backend:backend.display().to_string(), port:"8765".into(), root, page:Page::Dashboard, progress:None, child:None, busy:false, notice:"CHƯA KẾT NỐI — chọn sách hoặc thư mục checkpoint.".into(), error:false, healthy:false }
    }
}
impl Drop for App { fn drop(&mut self) { if let Some(mut child)=self.child.take(){let _=child.kill();let _=child.wait();} } }
fn main()->iced::Result { iced::application("AI BOOK TRANSLATOR / RAWBLOCK",update,view).theme(|_|Theme::Light).default_font(rb::BODY).subscription(|_|iced::time::every(Duration::from_secs(3)).map(|_|Message::Tick)).window_size((1200.0,850.0)).run() }
fn run_job(a:&mut App, op:&str)->Task<Message>{
    if a.busy {return Task::none();}
    a.busy=true; let root=a.root.clone(); let backend=a.backend.clone(); let work=a.work.clone(); let source=a.source.clone(); let font=a.font.clone(); let op=op.to_owned();
    Task::perform(async move { tokio::task::spawn_blocking(move || -> Result<Progress,String>{
        let call=|operation:&str| {let mut c=backend_command(&root,&backend)?; c.arg("--work").arg(resolve(&root,&work)).arg(operation); if operation=="init" {c.arg("--input").arg(resolve(&root,&source)).arg("--font").arg(resolve(&root,&font)); let glossary=root.join("glossary.example.txt"); if glossary.is_file(){c.arg("--glossary").arg(glossary);}} c.output().map_err(|e|format!("Cannot run {} in {}: {e}",resolve(&root,&backend).display(),root.display()))};
        if op!="status" {let o=call(&op)?; if !o.status.success(){return Err(String::from_utf8_lossy(&o.stderr).into_owned());}}
        let o=call("status")?; if !o.status.success(){return Err(String::from_utf8_lossy(&o.stderr).into_owned());} serde_json::from_slice(&o.stdout).map_err(|e|e.to_string())
    }).await.map_err(|e|e.to_string()).and_then(|r|r) },Message::Done)
}
fn update(a:&mut App,m:Message)->Task<Message>{
    match m {
        Message::Change(f,v)=>{if a.busy||(a.child.is_some()&&!matches!(f,Field::Source|Field::Font)){return Task::none();} match f{Field::Source=>a.source=v,Field::Work=>{a.work=v;a.progress=None;},Field::Font=>a.font=v,Field::Backend=>a.backend=v,Field::Port=>a.port=v}},
        Message::Navigate(p)=>a.page=p,
        Message::Pick(f)=>return Task::perform(async move {let p=match f{Field::Work=>rfd::AsyncFileDialog::new().pick_folder().await,Field::Source=>rfd::AsyncFileDialog::new().add_filter("PDF",&["pdf"]).pick_file().await,Field::Font=>rfd::AsyncFileDialog::new().add_filter("Font",&["ttf"]).pick_file().await,_=>rfd::AsyncFileDialog::new().pick_file().await};(f,p.map(|p|p.path().to_path_buf()))},|(f,p)|Message::Picked(f,p)),
        Message::Picked(f,Some(p))=>return update(a,Message::Change(f,p.display().to_string())),
        Message::Picked(_,None)=>{},
        Message::Init=>{return run_job(a,"init");},
        Message::Refresh=>{if !resolve(&a.root,&a.work).join("config.json").is_file(){a.progress=None; a.notice="Chưa đăng ký sách; MCP vẫn có thể hoạt động.".into();a.error=false;return health_job(a);} return Task::batch([run_job(a,"status"),health_job(a)]);},
        Message::Build=>{if a.progress.as_ref().is_some_and(|p|p.remaining==0 && p.total>0){return run_job(a,"build");}},
        Message::Done(r)=>{a.busy=false;match r{Ok(p)=>{a.progress=Some(p);a.error=false;a.notice="Đã đồng bộ checkpoint SQLite.".into();},Err(e)=>{a.progress=None;a.error=true;a.notice=e;}}},
        Message::Start=>{if a.child.is_none() && !a.busy {
            if !a.port.parse::<u16>().is_ok_and(|p|p>0){a.error=true;a.notice="Port không hợp lệ".into();return Task::none();}
            let result=(|| -> Result<Child,String> { let mut command=backend_command(&a.root,&a.backend)?; let work=resolve(&a.root,&a.work); let log_dir=a.root.join("logs"); std::fs::create_dir_all(&log_dir).map_err(|e|e.to_string())?; let log_path=log_dir.join("mcp.log"); let log=std::fs::OpenOptions::new().create(true).append(true).open(&log_path).map_err(|e|format!("Cannot open {}: {e}",log_path.display()))?; let err=log.try_clone().map_err(|e|e.to_string())?; command.arg("--work").arg(&work).args(["serve","--port",&a.port]).stdout(Stdio::from(log)).stderr(Stdio::from(err)).spawn().map_err(|e|format!("Cannot start {}: {e}",resolve(&a.root,&a.backend).display())) })();
            match result{Ok(c)=>{a.child=Some(c);a.healthy=false;a.error=false;a.notice="Đã khởi động tiến trình MCP. Kiểm tra tunnel trong ChatGPT.".into();},Err(e)=>{a.error=true;a.notice=e.to_string();}}
        }},
        Message::Stop=>{if let Some(mut c)=a.child.take(){let _=c.kill();let _=c.wait();a.healthy=false;a.notice="MCP đã dừng. Checkpoint vẫn được lưu.".into();}},
        Message::Tick=>{if let Some(c)=a.child.as_mut(){match c.try_wait(){Ok(Some(s))=>{a.child=None;a.healthy=false;a.error=true;a.notice=format!("MCP thoát: {s}. Xem logs/mcp.log.");return Task::none();},Err(e)=>{a.error=true;a.notice=e.to_string();},_=>{}}} if !a.busy && resolve(&a.root,&a.work).join("config.json").is_file(){return Task::batch([run_job(a,"status"),health_job(a)]);} return health_job(a);},
        Message::OpenPdf=>{let p=resolve(&a.root,&a.work).join("book_vi.pdf");if p.is_file(){let result=if cfg!(windows){Command::new("explorer").arg(&p).spawn()}else if cfg!(target_os="macos"){Command::new("open").arg(&p).spawn()}else{Command::new("xdg-open").arg(&p).spawn()};if let Err(e)=result{a.error=true;a.notice=e.to_string();}}},
        Message::CopyMcp=>{return iced::clipboard::write(format!("http://127.0.0.1:{}/mcp",a.port));},
        Message::TestMcp=>return health_job(a),
        Message::Health(ok)=>{a.healthy=ok;},
        Message::CopyInstructions=>{return iced::clipboard::write(include_str!("../../agent-instructions.md").to_owned());}
    } Task::none()
}
fn health_job(a:&App)->Task<Message>{
    let port=a.port.parse::<u16>().ok();
    Task::perform(async move { tokio::task::spawn_blocking(move || {
        use std::io::{Read, Write};
        let Some(port)=port else{return false;};
        let addr=std::net::SocketAddr::from(([127,0,0,1],port));
        let Ok(mut stream)=std::net::TcpStream::connect_timeout(&addr,Duration::from_secs(1)) else{return false;};
        let _=stream.set_read_timeout(Some(Duration::from_secs(1)));
        let _=stream.set_write_timeout(Some(Duration::from_secs(1)));
        if stream.write_all(b"GET /health HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n").is_err(){return false;}
        let mut reply=String::new();
        stream.read_to_string(&mut reply).is_ok() && reply.starts_with("HTTP/1.1 200") && reply.contains("ai-book-translator")
    }).await.unwrap_or(false) },Message::Health)
}
fn btn<'a>(label:&'a str,msg:Option<Message>,primary:bool,destructive:bool)->Element<'a,Message>{let b=button(text(label).size(14).font(rb::BODY)).padding([10,24]).style(move |_,s|rb::button_style(primary,destructive,s));b.on_press_maybe(msg).into()}
fn heading(s:&str,size:u16)->iced::widget::Text<'_>{text(s).font(rb::HEAD).size(size)}
fn field<'a>(label:&'a str,val:&'a str,f:Field,enabled:bool,picker:bool)->Element<'a,Message>{let mut input=text_input("Nhập đường dẫn...",val).font(rb::MONO).size(15).padding(12).style(rb::input);if enabled {input=input.on_input(move|v|Message::Change(f,v));}let mut r=row![input].spacing(8);if picker{r=r.push(btn("CHỌN",enabled.then_some(Message::Pick(f)),false,false));}column![heading(label,14),r].spacing(4).into()}
fn metric<'a>(label:&'a str,value:String)->Element<'a,Message>{container(column![text(label).size(14),text(value).font(rb::MONO).size(40)].spacing(8)).padding(24).width(Length::Fill).style(rb::panel).into()}
fn view(a:&App)->Element<'_,Message>{
 let ready=a.progress.as_ref();let done=ready.map(|p|p.completed).unwrap_or(0);let total=ready.map(|p|p.total).unwrap_or(0);let pending=ready.map(|p|p.remaining).unwrap_or(0);let percent=if total>0{(done as f32/total as f32*100.0).clamp(0.0,100.0)}else{0.0};let enabled=!a.busy&&a.child.is_none();
 let nav=container(row![heading("RAWBLOCK / 05",22),Space::with_width(Length::Fill),btn("TỔNG QUAN",Some(Message::Navigate(Page::Dashboard)),a.page==Page::Dashboard,false),btn("CẤU HÌNH",Some(Message::Navigate(Page::Setup)),a.page==Page::Setup,false),btn("HƯỚNG DẪN",Some(Message::Navigate(Page::Help)),a.page==Page::Help,false)].spacing(8).align_y(iced::Alignment::Center)).padding(16).width(Length::Fill).style(rb::panel);
 let body:Element<'_,Message>=match a.page {
 Page::Dashboard=>column![heading("BOOK TRANSLATOR",48),text("01 / CHATGPT WORKSPACE — MCP EDITION").font(rb::MONO).size(15),container(column![row![heading("TIẾN TRÌNH",32),Space::with_width(Length::Fill),text(format!("{percent:.1}%")).font(rb::MONO).size(40)],row![container(Space::with_height(24)).width(Length::FillPortion((percent*10.0) as u16)).style(rb::inverse),container(Space::with_height(24)).width(Length::FillPortion(((100.0-percent)*10.0) as u16)).style(rb::panel)].spacing(0),row![metric("TỔNG KHỐI",total.to_string()),metric("ĐÃ LƯU",done.to_string()),metric("CÒN LẠI",pending.to_string())].spacing(8)].spacing(16)).padding(24).style(rb::heavy),container(column![heading("02 / MCP SERVER",32),text(if a.healthy{"LOCAL MCP ONLINE — chưa xác minh tunnel"}else if a.child.is_some(){"ĐANG KHỞI ĐỘNG / CHƯA PHẢN HỒI"}else{"OFFLINE"}).color(if a.healthy{rb::GREEN}else{rb::BLACK}),row![text(format!("http://127.0.0.1:{}/mcp",a.port)).font(rb::MONO),Space::with_width(Length::Fill),btn("COPY MCP URL",Some(Message::CopyMcp),false,false)].align_y(iced::Alignment::Center),text("URL local dùng cho tunnel, không nhập trực tiếp vào ChatGPT.").size(14),btn("TEST CONNECTION",Some(Message::TestMcp),false,false),row![btn("KHỞI ĐỘNG",enabled.then_some(Message::Start),true,false),btn("DỪNG MCP",a.child.is_some().then_some(Message::Stop),false,true),btn("LÀM MỚI",(!a.busy).then_some(Message::Refresh),false,false)].spacing(8)].spacing(16)).padding(24).width(Length::Fill).style(rb::panel),container(column![heading("03 / PDF OUTPUT",32),text(if ready.is_some_and(|p|p.pdf_ready){"PDF đã sẵn sàng"}else{"Chỉ xuất PDF khi mọi khối đã được lưu."}),row![btn("XUẤT PDF",(!a.busy&&total>0&&pending==0).then_some(Message::Build),true,false),btn("MỞ PDF",ready.is_some_and(|p|p.pdf_ready).then_some(Message::OpenPdf),false,false)].spacing(8)].spacing(16)).padding(24).width(Length::Fill).style(rb::panel)].spacing(16).into(),
 Page::Setup=>column![heading("CẤU HÌNH",48),text("01 / ĐĂNG KÝ SÁCH HOẶC KHÔI PHỤC CHECKPOINT"),field("PDF NGUỒN",&a.source,Field::Source,!a.busy,true),field("THƯ MỤC CHECKPOINT",&a.work,Field::Work,enabled,true),text("Tạo sách mới: dùng đường dẫn thư mục chưa tồn tại. Tiếp tục: chọn thư mục đã có state.sqlite.").size(14),field("FONT PDF",&a.font,Field::Font,!a.busy,true),field("RUST BACKEND EXECUTABLE",&a.backend,Field::Backend,enabled,true),field("MCP PORT",&a.port,Field::Port,enabled,false),row![btn("ĐĂNG KÝ SÁCH",(!a.busy&&!a.source.is_empty()).then_some(Message::Init),true,false),btn("KHÔI PHỤC",(!a.busy).then_some(Message::Refresh),false,false)].spacing(8)].spacing(16).into(),
 Page::Help=>column![heading("HƯỚNG DẪN",48),text("01 / Build Cargo workspace và cài fonts theo README.").size(18),text("02 / Đăng ký sách hoặc mở checkpoint trong Cấu hình.").size(18),text("03 / Khởi động MCP; cấu hình Secure MCP Tunnel trong ChatGPT. Không mở server trực tiếp ra Internet.").size(18),text("04 / Thêm MCP vào Workspace Agent và cấu hình lịch chạy nếu được cấp quyền.").size(18),text("05 / Theo dõi số khối đã lưu. MCP không tự kích hoạt ChatGPT và không bỏ qua hạn mức Workspace.").size(18),btn("SAO CHÉP AGENT INSTRUCTIONS",Some(Message::CopyInstructions),true,false)].spacing(24).into()
 };
 let status=container(column![text(if a.busy{"ĐANG XỬ LÝ"}else if a.error{"LỖI"}else{"NHẬT KÝ TRẠNG THÁI"}).font(rb::HEAD).size(14),text(&a.notice).size(14)].spacing(4)).padding(16).width(Length::Fill).style(if a.error{rb::panel}else{rb::inverse});
 container(column![nav,scrollable(container(body).padding(24).width(Length::Fill)).height(Length::Fill),status].spacing(8)).padding(8).width(Length::Fill).height(Length::Fill).style(|_|iced::widget::container::Style{background:Some(rb::WHITE.into()),text_color:Some(rb::BLACK),..Default::default()}).into()
}
