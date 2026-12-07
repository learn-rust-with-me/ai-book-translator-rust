use iced_design_framework::{runtime_design, Tokens, Design, components, layout::{Layout,Section}};
mod tunnel;
mod engine;
use engine::{Engine, Settings};
use tunnel::{Config, Manager, Provider, Probe};
use iced::{widget::{column, container, row, scrollable, text, text_input, Space}, Element, Length, Task, Subscription};
use serde::Deserialize;
use std::{path::{Path, PathBuf}, process::{Child, Command, Stdio}, time::{Duration, Instant, SystemTime, UNIX_EPOCH}};

#[derive(Debug, Clone, Default, Deserialize)]
struct Progress { total: u64, completed: u64, remaining: u64, pdf_ready: bool }
#[derive(Debug, Clone, Copy)]
enum Field { Source, Work, Font, Backend, Port, PublicUrl }
#[derive(Debug, Clone, Copy, PartialEq)]
enum Page { Dashboard, Setup, Help, Appearance, Engine }
#[derive(Debug, Clone)]
enum Message { Change(Field,String), Pick(Field), Picked(Field,Option<PathBuf>), Navigate(Page), Init, Refresh, Build, Start, Stop, Tick, Done(Result<Progress,String>), OpenPdf, CopyInstructions, CopyMcp, TestMcp, Health(u64,Probe), StartTunnel, StopTunnel, CopyPublic, SelectBook(String), Provider(Provider), SaveConfig, Retry(bool), ChangeDesign(Design), ImportTheme, ThemeImported(Result<Tokens,String>), ExportTheme, ThemeExported(Result<(),String>), RemoveTheme, ChooseEngine(Engine), Model(String), LocalUrl(String), ChunkLimit(String), SaveEngine, StartTranslation, StopTranslation, ReverseLayout, ResetLayout, EditRadius(u16), EditGap(u16) }
struct App { layout:Layout, engine:Settings, worker:Option<Child>, design:Design, themes:Vec<Tokens>, source:String, work:String, font:String, backend:String, port:String, root:PathBuf, page:Page, progress:Option<Progress>, child:Option<Child>, busy:bool, notice:String, error:bool, healthy:bool, tunnel:Manager, config:Config, public_url:String, books:Vec<String>, oauth:bool, pending:bool, resource:Option<String>, binding:Option<PathBuf>, probe_busy:bool, epoch:u64, last_probe:Option<Instant>, connection:String }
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
        let (mut config,load_notice)=match Config::load(&root){Ok(c)=>(c,"CHƯA KẾT NỐI — chọn sách hoặc thư mục checkpoint.".to_owned()),Err(e)=>(Config::default(),format!("Không đọc được cấu hình: {e}"))};
        if config.provider!=Provider::Quick&&config.url().is_empty(){if let Ok(u)=std::env::var("BOOK_PUBLIC_URL"){if let Ok(u)=tunnel::canonical_url(&u){config.set_url(u)}}}
        let public_url=config.url().to_owned();
        let (themes,theme_notice)=match runtime_design::load_registry(&root){Ok(v)=>(v,None),Err(e)=>(Vec::new(),Some(format!("Không đọc được theme registry: {e}")))};
        let (design,appearance_notice)=match Design::load(&root){Ok(d)=>(d,None),Err(e)=>(Design::default(),Some(format!("Không đọc được appearance: {e}")))};
        let design=match design { Design::Custom(t) if !themes.contains(&t)=>Design::default(), d=>d };
        let load_notice=theme_notice.or(appearance_notice).unwrap_or(load_notice);
        Self { layout:std::fs::read_to_string(root.join("dashboard-layout.json")).ok().and_then(|v|Layout::parse(&v).ok()).unwrap_or_default(), engine:Settings::load(&root), worker:None, design, themes, source:String::new(), work:if config.work.is_empty(){root.join("work/book").display().to_string()}else{config.work.clone()}, font:if config.font.is_empty(){if cfg!(windows) {"C:/Windows/Fonts/arial.ttf".into()} else {"/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf".into()}}else{config.font.clone()}, backend:if config.backend.is_empty(){backend.display().to_string()}else{config.backend.clone()}, port:config.port.clone(), root, page:Page::Dashboard, progress:None, child:None, busy:false, notice:load_notice, error:false, healthy:false, tunnel:Manager::default(), config, public_url, books:Vec::new(), oauth:false,pending:false,resource:None,binding:None,probe_busy:false,epoch:0,last_probe:None,connection:"Chưa kiểm tra kết nối".into() }

    }
}
impl Drop for App { fn drop(&mut self) { stop_worker(self); stop_all(self); } }
fn stop_worker(a:&mut App){if let Some(mut c)=a.worker.take(){let _=c.kill();let _=c.wait();}}
fn start_worker(a:&mut App)->Result<(),String>{
 if a.worker.is_some()||a.child.is_some()||a.busy{return Err("Stop MCP and other jobs before direct translation".into())}if a.engine.engine==Engine::Workspace{return Err("Use MCP for Workspace mode".into())}if !resolve(&a.root,&a.work).join("config.json").is_file(){return Err("Register a book first".into())}if a.engine.model.trim().is_empty(){return Err("Enter a model ID".into())}if let Some(k)=a.engine.engine.key(){if std::env::var(k).ok().filter(|v|!v.trim().is_empty()).is_none(){return Err(format!("Missing {k}; restart GUI from configured terminal"))}}
 let mut cmd=backend_command(&a.root,&a.backend)?;cmd.arg("--work").arg(resolve(&a.root,&a.work)).args(["translate","--engine",a.engine.engine.cli(),"--model",&a.engine.model,"--local-url",&a.engine.local_url]);if !a.engine.max_chunks.trim().is_empty(){let n=a.engine.max_chunks.parse::<u64>().map_err(|_|"Invalid chunk limit".to_owned())?;if n==0{return Err("Chunk limit must be positive or blank".into())}cmd.arg("--max-chunks").arg(n.to_string());}
 let dir=a.root.join("logs");std::fs::create_dir_all(&dir).map_err(|e|e.to_string())?;let log=std::fs::File::create(dir.join("translation.log")).map_err(|e|e.to_string())?;let err=log.try_clone().map_err(|e|e.to_string())?;a.worker=Some(cmd.stdout(Stdio::from(log)).stderr(Stdio::from(err)).spawn().map_err(|e|e.to_string())?);Ok(())}
fn invalidate(a:&mut App){a.epoch=a.epoch.wrapping_add(1);a.probe_busy=false;a.last_probe=None;}
fn stop_all(a:&mut App){a.tunnel.stop();if let Some(mut c)=a.child.take(){let _=c.kill();let _=c.wait();}if let Some(p)=a.binding.take(){let _=std::fs::remove_file(p);}a.healthy=false;a.oauth=false;a.pending=false;a.resource=None;a.connection="MCP đã dừng".into();invalidate(a);}
fn save_config(a:&mut App)->Result<(),String>{let value=if a.public_url.trim().is_empty(){String::new()}else{tunnel::canonical_url(&a.public_url)?};a.public_url=value.clone();a.config.set_url(value);a.config.port=a.port.clone();a.config.work=a.work.clone();a.config.font=a.font.clone();a.config.backend=a.backend.clone();a.config.save(&a.root)}
fn retry_tunnel(a:&mut App)->String{
    if a.config.provider==Provider::Quick&&!a.public_url.is_empty(){a.tunnel.stop();return "Quick Tunnel đã có URL; dừng MCP và khởi động lại để cấp URL/audience mới. Không tự đổi URL sau khi đã gắn OAuth.".into();}
    a.tunnel.retry(a.config.retry)
}
fn start_tunnel(a:&mut App)->Result<(),String>{
    if a.child.is_none()||!a.healthy||!a.oauth{return Err("Cần MCP do GUI quản lý đang chạy và đã xác minh chế độ OAuth.".into())}
    if a.pending {if a.config.provider==Provider::Cloudflare||a.binding.is_none()||!a.public_url.is_empty(){return Err("OAuth đang chờ URL; chỉ cho phép Ngrok hoặc Cloudflare Quick tự khám phá.".into())}}
    else {if a.config.provider==Provider::Quick{return Err("Quick Tunnel đổi URL; dừng và khởi động lại MCP trước khi tạo tunnel mới.".into())}let expected=tunnel::canonical_url(&a.public_url)?;if a.resource.as_deref()!=Some(expected.as_str()){return Err("OAuth audience khác Public URL; dừng MCP, sửa cấu hình rồi khởi động lại.".into())}}
    let port=a.port.parse::<u16>().map_err(|_|"Port không hợp lệ".to_owned())?;
    a.tunnel.start(&a.root,a.config.provider,port,&a.public_url)?;invalidate(a);a.notice=format!("Đã khởi động {}; đang xác minh HTTPS.",a.config.provider);a.error=false;Ok(())
}
fn main()->iced::Result { iced::application("AI BOOK TRANSLATOR",update,view).theme(|a:&App|a.design.theme()).subscription(|_|iced::time::every(Duration::from_secs(3)).map(|_|Message::Tick)).window_size((1200.0,850.0)).run() }
fn run_job(a:&mut App, op:&str)->Task<Message>{
    if a.busy {return Task::none();}
    a.busy=true; let root=a.root.clone(); let backend=a.backend.clone(); let work=a.work.clone(); let source=a.source.clone(); let font=a.font.clone(); let op=op.to_owned();
    Task::perform(async move { tokio::task::spawn_blocking(move || -> Result<Progress,String>{
        let call=|operation:&str| {let mut c=backend_command(&root,&backend)?; c.arg("--work").arg(resolve(&root,&work)).arg(operation); if operation=="init" {c.arg("--input").arg(resolve(&root,&source)).arg("--font").arg(resolve(&root,&font)); let glossary=root.join("glossary.example.txt"); if glossary.is_file(){c.arg("--glossary").arg(glossary);}} c.output().map_err(|e|format!("Cannot run {} in {}: {e}",resolve(&root,&backend).display(),root.display()))};
        if op!="status" {let o=call(&op)?; if !o.status.success(){return Err(String::from_utf8_lossy(&o.stderr).into_owned());}}
        let o=call("status")?; if !o.status.success(){return Err(String::from_utf8_lossy(&o.stderr).into_owned());} serde_json::from_slice(&o.stdout).map_err(|e|e.to_string())
    }).await.map_err(|e|e.to_string()).and_then(|r|r) },Message::Done)
}
fn scan_books(a:&mut App){let work=resolve(&a.root,&a.work);let Some(parent)=work.parent() else{return};a.books=std::fs::read_dir(parent).into_iter().flatten().filter_map(Result::ok).filter(|e|e.file_type().is_ok_and(|t|t.is_dir())&&e.path().join("config.json").is_file()).map(|e|e.file_name().to_string_lossy().into_owned()).collect();a.books.sort();}
fn update(a:&mut App,m:Message)->Task<Message>{
    match m {
        action @ (Message::EditRadius(_)|Message::EditGap(_))=>{if let Design::Custom(mut t)=a.design{let old=t;match action{Message::EditRadius(v)=>t.card_radius=v,Message::EditGap(v)=>t.gap=v,_=>{}}if let Ok(t)=t.validate(){let next:Vec<_>=a.themes.iter().map(|v|if *v==old{t}else{*v}).collect();match runtime_design::save_registry(&a.root,&next){Ok(())=>{a.themes=next;a.design=Design::Custom(t);if let Err(e)=a.design.save(&a.root){a.notice=e;a.error=true;}},Err(e)=>{a.notice=e;a.error=true;}}}}},
        action @ (Message::ReverseLayout|Message::ResetLayout)=>{let mut next=a.layout.clone();if matches!(action,Message::ReverseLayout){next.sections.reverse();}else{next=Layout::default();}match serde_json::to_vec_pretty(&next).map_err(|e|e.to_string()).and_then(|v|std::fs::write(a.root.join("dashboard-layout.json"),v).map_err(|e|e.to_string())){Ok(())=>{a.layout=next;a.notice="Dashboard layout saved".into();},Err(e)=>{a.error=true;a.notice=e;}}},
        Message::ChooseEngine(v)=>if a.worker.is_none(){a.engine.engine=v;a.engine.model.clear();},
        Message::Model(v)=>if a.worker.is_none(){a.engine.model=v;},
        Message::LocalUrl(v)=>if a.worker.is_none(){a.engine.local_url=v;},
        Message::ChunkLimit(v)=>if a.worker.is_none(){a.engine.max_chunks=v;},
        Message::SaveEngine=>match a.engine.save(&a.root){Ok(())=>{a.notice="Saved engine settings (no secrets)".into();a.error=false;},Err(e)=>{a.notice=e;a.error=true;}},
        Message::StartTranslation=>match start_worker(a){Ok(())=>{a.notice="Translation started; logs/translation.log".into();a.error=false;},Err(e)=>{a.notice=e;a.error=true;}},
        Message::StopTranslation=>{stop_worker(a);a.notice="Translation stopped; saved chunks retained".into();},
        Message::Change(f,v)=>{if a.worker.is_some()||a.busy||(a.child.is_some()&&!matches!(f,Field::Source|Field::Font|Field::Work)){return Task::none();} match f{Field::Source=>a.source=v,Field::Work=>{if a.child.is_some()&&resolve(&a.root,&v).parent()!=resolve(&a.root,&a.work).parent(){a.notice="Dừng MCP trước khi đổi thư viện.".into();return Task::none();}a.work=v;a.progress=None;},Field::Font=>a.font=v,Field::Backend=>a.backend=v,Field::Port=>{a.port=v;invalidate(a);},Field::PublicUrl=>a.public_url=v}},
        Message::Navigate(p)=>a.page=p,
        Message::ChangeDesign(d)=>{match d.save(&a.root){Ok(())=>{a.design=d;a.notice=format!("Đã áp dụng giao diện {d}");a.error=false;},Err(e)=>{a.notice=format!("Không lưu được giao diện: {e}");a.error=true;}}},
        Message::ImportTheme=>return Task::perform(async {
            let Some(file)=rfd::AsyncFileDialog::new().add_filter("Runtime design",&["json","md"]).pick_file().await else{return None};
            let path=file.path().to_path_buf();
            Some(tokio::task::spawn_blocking(move ||runtime_design::import(&path)).await.map_err(|e|e.to_string()).and_then(|r|r))
        },|result|Message::ThemeImported(result.unwrap_or_else(||Err("Đã hủy chọn theme".into())))),
        Message::ThemeImported(result)=>match result.and_then(|t|runtime_design::register(&a.root,&a.themes,t).map(|r|(t,r))){Ok((t,r))=>{a.themes=r;return update(a,Message::ChangeDesign(Design::Custom(t)));},Err(e)=>{a.error=true;a.notice=e;}},
        Message::ExportTheme=>if let Design::Custom(t)=a.design{return Task::perform(async move {
            let Some(file)=rfd::AsyncFileDialog::new().add_filter("JSON",&["json"]).set_file_name("theme.json").save_file().await else{return Err("Đã hủy xuất theme".into())};
            let path=file.path().to_path_buf();tokio::task::spawn_blocking(move ||t.export(&path)).await.map_err(|e|e.to_string()).and_then(|r|r)
        },Message::ThemeExported)},
        Message::ThemeExported(result)=>match result{Ok(())=>{a.error=false;a.notice="Đã xuất theme JSON".into();},Err(e)=>{a.error=true;a.notice=e;}},
        Message::RemoveTheme=>if let Design::Custom(t)=a.design{let next:Vec<_>=a.themes.iter().copied().filter(|v|*v!=t).collect();match runtime_design::save_registry(&a.root,&next){Ok(())=>{a.themes=next;a.design=Design::RawBlock;match a.design.save(&a.root){Ok(())=>{a.error=false;a.notice="Đã xóa theme và trở về RawBlock".into();},Err(e)=>{a.error=true;a.notice=format!("Theme đã xóa nhưng không lưu được appearance: {e}");}}},Err(e)=>{a.error=true;a.notice=e;}}},
        Message::Pick(f)=>return Task::perform(async move {let p=match f{Field::Work=>rfd::AsyncFileDialog::new().pick_folder().await,Field::Source=>rfd::AsyncFileDialog::new().add_filter("PDF",&["pdf"]).pick_file().await,Field::Font=>rfd::AsyncFileDialog::new().add_filter("Font",&["ttf"]).pick_file().await,_=>rfd::AsyncFileDialog::new().pick_file().await};(f,p.map(|p|p.path().to_path_buf()))},|(f,p)|Message::Picked(f,p)),
        Message::Picked(f,Some(p))=>return update(a,Message::Change(f,p.display().to_string())),
        Message::Picked(_,None)=>{},
        Message::Provider(p)=>{if a.child.is_some()||a.tunnel.active(){a.notice="Dừng MCP và tunnel trước khi đổi provider (OAuth audience thay đổi).".into();return Task::none();}a.config.set_url(a.public_url.clone());a.config.provider=p;a.public_url=a.config.url().to_owned();invalidate(a);a.notice=format!("Đã chọn {p}. Kiểm tra URL và khởi động MCP lại.");},
        Message::Retry(v)=>{a.config.retry=v;if !v&&a.tunnel.retry_at.take().is_some(){a.notice="Đã hủy retry tự động.".into();invalidate(a);}},
        Message::SaveConfig=>match save_config(a){Ok(())=>{a.error=false;a.notice="Đã lưu cấu hình (không lưu token/secret).".into();},Err(e)=>{a.error=true;a.notice=e;}},
        Message::Init=>{if a.worker.is_some(){return Task::none();}return run_job(a,"init");},
        Message::Refresh=>{if !resolve(&a.root,&a.work).join("config.json").is_file(){a.progress=None; a.notice="Chưa đăng ký sách; MCP vẫn có thể hoạt động.".into();a.error=false;return health_job(a);} return Task::batch([run_job(a,"status"),health_job(a)]);},
        Message::Build=>{if a.worker.is_none()&&a.progress.as_ref().is_some_and(|p|p.remaining==0 && p.total>0){return run_job(a,"build");}},
        Message::Done(r)=>{a.busy=false;match r{Ok(p)=>{a.progress=Some(p);a.error=false;if !a.tunnel.active()&&a.worker.is_none()&&!a.notice.starts_with("Translation") {a.notice="Đã đồng bộ checkpoint SQLite.".into();}},Err(e)=>{a.progress=None;a.error=true;a.notice=e;}}},
        Message::Start=>{if a.worker.is_none() && a.child.is_none() && !a.busy {
            let Ok(port)=a.port.parse::<u16>()else{a.error=true;a.notice="Port không hợp lệ".into();return Task::none()};
            if port==0||std::net::TcpStream::connect_timeout(&std::net::SocketAddr::from(([127,0,0,1],port)),Duration::from_millis(150)).is_ok(){a.error=true;a.notice="Port không hợp lệ hoặc đang được sử dụng.".into();return Task::none();}
            let result=(|| -> Result<Child,String> {
                let mut command=backend_command(&a.root,&a.backend)?;let work=resolve(&a.root,&a.work);let log_dir=a.root.join("logs");std::fs::create_dir_all(&log_dir).map_err(|e|e.to_string())?;
                command.env_remove("BOOK_OAUTH_RESOURCE_FILE").env_remove("TUNNEL_TOKEN").env_remove("NGROK_AUTHTOKEN");
                if std::env::var("BOOK_AUTH_MODE").ok().as_deref()==Some("oauth"){
                    if a.config.provider==Provider::Quick||(a.public_url.trim().is_empty()&&a.config.provider==Provider::Ngrok){
                        if a.config.provider==Provider::Quick{a.public_url.clear();}
                        let nonce=SystemTime::now().duration_since(UNIX_EPOCH).map_err(|e|e.to_string())?.as_nanos();
                        let path=log_dir.join(format!("oauth-resource-{}-{nonce}.txt",std::process::id()));
                        std::fs::OpenOptions::new().write(true).create_new(true).open(&path).map_err(|e|e.to_string())?;
                        command.env_remove("BOOK_PUBLIC_URL").env("BOOK_OAUTH_RESOURCE_FILE",&path);a.binding=Some(path);
                    }else{let u=tunnel::canonical_url(&a.public_url)?;a.public_url=u.clone();command.env("BOOK_PUBLIC_URL",u);}
                }
                let log=std::fs::OpenOptions::new().create(true).append(true).open(log_dir.join("mcp.log")).map_err(|e|e.to_string())?;let err=log.try_clone().map_err(|e|e.to_string())?;
                command.arg("--work").arg(&work).args(["serve","--port",&a.port]).stdout(Stdio::from(log)).stderr(Stdio::from(err)).spawn().map_err(|e|format!("Cannot start {}: {e}",resolve(&a.root,&a.backend).display()))
            })();
            match result{Ok(c)=>{a.child=Some(c);a.healthy=false;a.oauth=false;a.error=false;invalidate(a);a.notice="MCP đang khởi động. Xem trạng thái kiểm tra kết nối.".into();return health_job(a);},Err(e)=>{stop_all(a);a.error=true;a.notice=e;}}
        }},
        Message::Stop=>{stop_all(a);a.notice="MCP và tunnel đã dừng. Checkpoint vẫn được lưu.".into();},
        Message::Tick=>{
            if let Some(c)=a.worker.as_mut(){match c.try_wait(){Ok(Some(status))=>{a.worker=None;a.error=!status.success();a.notice=format!("Translation process exited: {status}; see logs/translation.log");},Err(e)=>{a.error=true;a.notice=e.to_string();},_=>{}}}
            scan_books(a);
            if let Some(c)=a.child.as_mut(){match c.try_wait(){Ok(Some(s))=>{stop_all(a);a.error=true;a.notice=format!("MCP thoát: {s}. Xem logs/mcp.log.");return Task::none();},Err(e)=>{stop_all(a);a.error=true;a.notice=e.to_string();return Task::none();},_=>{}}}
            if a.tunnel.child.is_some(){
                let limited=a.tunnel.log_429(&a.root);
                let exited=match a.tunnel.child.as_mut().unwrap().try_wait(){Ok(v)=>v.is_some(),Err(_)=>true};
                let timeout=!a.tunnel.verified&&a.tunnel.started.is_some_and(|t|t.elapsed()>Duration::from_secs(60));
                if limited||exited||timeout{let reason=if limited{"HTTP 429 / rate limit"}else if exited{"Tiến trình tunnel thoát"}else{"Timeout xác minh HTTPS"};let retry=retry_tunnel(a);a.notice=format!("{reason}. {retry}");a.error=true;invalidate(a);}
            }
            if a.tunnel.retry_at.is_some_and(|t|Instant::now()>=t){a.tunnel.retry_at=None;if let Err(e)=start_tunnel(a){let retry=retry_tunnel(a);a.notice=format!("{e}. {retry}");a.error=true;}}
            let probe=if a.last_probe.map_or(true,|t|t.elapsed()>=Duration::from_secs(12)){health_job(a)}else{Task::none()};
            if !a.busy&&resolve(&a.root,&a.work).join("config.json").is_file(){return Task::batch([run_job(a,"status"),probe]);}return probe;
        },
        Message::OpenPdf=>{let p=resolve(&a.root,&a.work).join("book_vi.pdf");if p.is_file(){let result=if cfg!(windows){Command::new("explorer").arg(&p).spawn()}else if cfg!(target_os="macos"){Command::new("open").arg(&p).spawn()}else{Command::new("xdg-open").arg(&p).spawn()};if let Err(e)=result{a.error=true;a.notice=e.to_string();}}},
        Message::SelectBook(key)=>{if a.worker.is_none()&&!a.busy{let w=resolve(&a.root,&a.work);if let Some(parent)=w.parent(){a.work=parent.join(key).display().to_string();a.progress=None;return update(a,Message::Refresh);}}},
        Message::CopyPublic=>{if a.tunnel.verified{return iced::clipboard::write(a.public_url.clone());}},
        Message::StartTunnel=>{if !a.tunnel.active(){a.tunnel.attempt=0;if let Err(e)=start_tunnel(a){a.error=true;a.notice=e;}else{return health_job(a);}}},
        Message::StopTunnel=>{a.tunnel.stop();a.tunnel.attempt=0;invalidate(a);a.connection="Tunnel đã dừng".into();a.notice="Tunnel đã dừng; retry đã hủy.".into();},
        Message::CopyMcp=>{return iced::clipboard::write(format!("http://127.0.0.1:{}/mcp",a.port));},
        Message::TestMcp=>return health_job(a),
        Message::Health(epoch,p)=>{
            if epoch!=a.epoch{return Task::none();}a.probe_busy=false;a.healthy=p.local;a.oauth=p.oauth;a.pending=p.pending;a.resource=p.resource.clone();a.connection=p.detail.clone();
            if a.tunnel.child.is_some(){
                if !p.local||!p.oauth{a.tunnel.stop();a.error=true;a.notice="Mất xác nhận OAuth local; đã dừng tunnel để bảo vệ dữ liệu.".into();invalidate(a);return Task::none();}
                if p.limited{let retry=retry_tunnel(a);a.notice=format!("{}. {retry}",p.detail);a.error=true;invalidate(a);return Task::none();}
                if p.pending&&a.config.provider!=Provider::Cloudflare&&a.public_url.is_empty(){
                    if let (Some(url),Some(path))=(p.discovered,a.binding.as_ref()){
                        match std::fs::write(path,&url){Ok(())=>{a.public_url=url;a.config.set_url(a.public_url.clone());a.pending=false;a.connection="Đã phát hiện Public URL; đang xác minh OAuth audience.".into();if let Err(e)=save_config(a){a.notice=format!("Không lưu được cấu hình: {e}");}invalidate(a);return health_job(a);},Err(e)=>{a.tunnel.stop();a.error=true;a.notice=format!("Không thể gắn OAuth resource: {e}");return Task::none();}}
                    }
                }
                if p.public{a.tunnel.verified=true;a.tunnel.attempt=0;a.error=false;}else if a.tunnel.verified{a.tunnel.verified=false;a.tunnel.started=Some(Instant::now());}
            }
        },
        Message::CopyInstructions=>{return iced::clipboard::write(include_str!("../../agent-instructions.md").to_owned());}
    } Task::none()
}
fn health_job(a:&mut App)->Task<Message>{
    if a.probe_busy{return Task::none();}let Ok(port)=a.port.parse::<u16>()else{return Task::none()};a.probe_busy=true;a.last_probe=Some(Instant::now());let epoch=a.epoch;let provider=a.config.provider;let expected=tunnel::canonical_url(&a.public_url).ok();let running=a.tunnel.child.is_some();let quick=a.tunnel.discovered.clone();
    Task::perform(async move{tunnel::probe(port,provider,expected,running,quick).await},move|p|Message::Health(epoch,p))
}
fn body_text<'a>(d:Design,s:impl Into<String>)->iced::widget::Text<'a>{{let owned:String=s.into();text(owned).font(d.body())}}
fn btn<'a>(d:Design,label:&'a str,msg:Option<Message>,primary:bool,destructive:bool)->Element<'a,Message>{components::action(d,label,msg,primary,destructive)}
fn heading(d:Design,s:&str,size:u16)->iced::widget::Text<'_>{body_text(d,s).font(d.head()).size(d.headline_size(size))}
fn field<'a>(d:Design,label:&'a str,val:&'a str,f:Field,enabled:bool,picker:bool)->Element<'a,Message>{let mut input=text_input("Nhập đường dẫn...",val).font(d.mono()).size(15).padding(12).style(move |_,s|d.input(s));if enabled {input=input.on_input(move|v|Message::Change(f,v));}let mut r=row![input].spacing(8);if picker{r=r.push(btn(d,"CHỌN",enabled.then_some(Message::Pick(f)),false,false));}column![heading(d,label,14),r].spacing(4).into()}
fn metric<'a>(d:Design,label:&'a str,value:String)->Element<'a,Message>{container(column![body_text(d,label).size(14),body_text(d,value).font(d.mono()).size(40)].spacing(8)).padding(24).width(Length::Fill).style(move |_|d.panel(false)).into()}
fn view(a:&App)->Element<'_,Message>{
 let d=a.design;
 let ready=a.progress.as_ref();let done=ready.map(|p|p.completed).unwrap_or(0);let total=ready.map(|p|p.total).unwrap_or(0);let pending=ready.map(|p|p.remaining).unwrap_or(0);let percent=if total>0{(done as f32/total as f32*100.0).clamp(0.0,100.0)}else{0.0};let enabled=!a.busy&&a.child.is_none()&&a.worker.is_none();
 let designs:Vec<Design>=Design::ALL.into_iter().chain(a.themes.iter().copied().map(Design::Custom)).collect();
 let nav=container(row![heading(d,"BOOK / 06",22),iced::widget::pick_list(designs.clone(),Some(d),Message::ChangeDesign).font(d.body()).text_size(14),Space::with_width(Length::Fill),btn(d,"TỔNG QUAN",Some(Message::Navigate(Page::Dashboard)),a.page==Page::Dashboard,false),btn(d,"CẤU HÌNH",Some(Message::Navigate(Page::Setup)),a.page==Page::Setup,false),btn(d,"GIAO DIỆN",Some(Message::Navigate(Page::Appearance)),a.page==Page::Appearance,false),btn(d,"AI ENGINE",Some(Message::Navigate(Page::Engine)),a.page==Page::Engine,false),btn(d,"HƯỚNG DẪN",Some(Message::Navigate(Page::Help)),a.page==Page::Help,false)].spacing(8).align_y(iced::Alignment::Center)).padding(16).width(Length::Fill).style(move |_|d.panel(false));
 let selected=resolve(&a.root,&a.work).file_name().map(|s|s.to_string_lossy().into_owned()).filter(|s|a.books.contains(s));
 let selector=iced::widget::pick_list(a.books.clone(),selected,Message::SelectBook).font(d.body()).placeholder("Chọn sách đã đăng ký");
 let providers=vec![Provider::Ngrok,Provider::Cloudflare,Provider::Quick];
 let mut provider_picker=iced::widget::pick_list(providers,Some(a.config.provider),Message::Provider).font(d.body());if !enabled||a.tunnel.active(){provider_picker=provider_picker.placeholder("Dừng MCP trước khi đổi provider");}
 let tunnel_state=if a.tunnel.verified{"PUBLIC HTTPS VERIFIED".to_owned()}else if let Some(t)=a.tunnel.retry_at{format!("RETRY {}/5 — {}s",a.tunnel.attempt,t.saturating_duration_since(Instant::now()).as_secs())}else if a.tunnel.child.is_some(){"ĐANG XÁC MINH HTTPS".into()}else{"TUNNEL OFFLINE".into()};
 let tunnel_panel=container(column![heading(d,"TUNNEL MANAGER / OAUTH",24),body_text(d,tunnel_state).font(d.mono()),body_text(d,&a.connection).size(14),body_text(d,if a.oauth{if a.pending{"OAUTH PENDING — tools bị khóa"}else{"OAUTH REQUIRED"}}else{"LOCAL ONLY — không mở tunnel"}).color(if a.oauth{d.success()}else{d.ink()}),field(d,"PUBLIC HTTPS URL (Ngrok/Quick: tự phát hiện)",&a.public_url,Field::PublicUrl,enabled&&a.config.provider!=Provider::Quick,false),provider_picker,iced::widget::checkbox("Tự retry có giới hạn",a.config.retry).on_toggle(Message::Retry),row![btn(d,"START TUNNEL",(!a.tunnel.active()&&a.healthy&&a.oauth&&a.child.is_some()).then_some(Message::StartTunnel),true,false),btn(d,"STOP TUNNEL",a.tunnel.active().then_some(Message::StopTunnel),false,true),btn(d,"COPY HTTPS",a.tunnel.verified.then_some(Message::CopyPublic),false,false)].spacing(8),row![btn(d,"TEST LOCAL + PUBLIC",Some(Message::TestMcp),false,false),btn(d,"LƯU CẤU HÌNH",Some(Message::SaveConfig),false,false)].spacing(8),body_text(d,"Muốn đổi provider: dừng MCP/tunnel, chọn provider khác, kiểm tra OAuth audience, khởi động lại. Không tự chuyển provider.").size(14)].spacing(8)).padding(24).width(Length::Fill).style(move |_|d.panel(false));
 let editor:Element<'_,Message>=if let Design::Custom(t)=d{column![body_text(d,format!("Card radius: {}",t.card_radius)),iced::widget::slider(0..=64,t.card_radius,Message::EditRadius),body_text(d,format!("Spacing: {}",t.gap)),iced::widget::slider(4..=48,t.gap,Message::EditGap)].spacing(8).into()}else{body_text(d,"Import a custom theme to edit radius and spacing.").into()};
 let body:Element<'_,Message>=match a.page {
 Page::Dashboard=>{let mut sections=column![heading(d,"BOOK TRANSLATOR",48),body_text(d,"01 / CHATGPT WORKSPACE — MCP EDITION").font(d.mono()).size(15),selector].spacing(d.gap());let mut progress_panel=Some(container(column![row![heading(d,"TIẾN TRÌNH",32),Space::with_width(Length::Fill),body_text(d,format!("{percent:.1}%")).font(d.mono()).size(40)],row![container(Space::with_height(24)).width(Length::FillPortion((percent*10.0) as u16)).style(move |_|d.inverse()),container(Space::with_height(24)).width(Length::FillPortion(((100.0-percent)*10.0) as u16)).style(move |_|d.panel(false))].spacing(0),row![metric(d,"TỔNG KHỐI",total.to_string()),metric(d,"ĐÃ LƯU",done.to_string()),metric(d,"CÒN LẠI",pending.to_string())].spacing(8)].spacing(d.gap())).padding(24).style(move |_|d.panel(true)));let mut mcp_panel=Some(container(column![heading(d,"02 / MCP SERVER",32),body_text(d,if a.healthy{"LOCAL MCP ONLINE — chưa xác minh tunnel"}else if a.child.is_some(){"ĐANG KHỞI ĐỘNG / CHƯA PHẢN HỒI"}else{"OFFLINE"}).color(if a.healthy{d.success()}else{d.ink()}),row![body_text(d,format!("http://127.0.0.1:{}/mcp",a.port)).font(d.mono()),Space::with_width(Length::Fill),btn(d,"COPY MCP URL",Some(Message::CopyMcp),false,false)].align_y(iced::Alignment::Center),body_text(d,"URL local dùng cho tunnel, không nhập trực tiếp vào ChatGPT.").size(14),btn(d,"TEST CONNECTION",Some(Message::TestMcp),false,false),row![btn(d,"KHỞI ĐỘNG",enabled.then_some(Message::Start),true,false),btn(d,"DỪNG MCP",a.child.is_some().then_some(Message::Stop),false,true),btn(d,"LÀM MỚI",(!a.busy).then_some(Message::Refresh),false,false)].spacing(8)].spacing(d.gap())).padding(24).width(Length::Fill).style(move |_|d.panel(false)));let mut tunnel_panel=Some(tunnel_panel);let mut pdf_panel=Some(container(column![heading(d,"03 / PDF OUTPUT",32),body_text(d,if ready.is_some_and(|p|p.pdf_ready){"PDF đã sẵn sàng"}else{"Chỉ xuất PDF khi mọi khối đã được lưu."}),row![btn(d,"XUẤT PDF",(!a.busy&&total>0&&pending==0).then_some(Message::Build),true,false),btn(d,"MỞ PDF",ready.is_some_and(|p|p.pdf_ready).then_some(Message::OpenPdf),false,false)].spacing(8)].spacing(d.gap())).padding(24).width(Length::Fill).style(move |_|d.panel(false)));for section in &a.layout.sections {match section{Section::Progress=>if let Some(p)=progress_panel.take(){sections=sections.push(p)},Section::Mcp=>if let Some(p)=mcp_panel.take(){sections=sections.push(p)},Section::Tunnel=>if let Some(p)=tunnel_panel.take(){sections=sections.push(p)},Section::Pdf=>if let Some(p)=pdf_panel.take(){sections=sections.push(p)}}}sections.into()},
 Page::Setup=>column![heading(d,"CẤU HÌNH",48),body_text(d,"01 / ĐĂNG KÝ SÁCH HOẶC KHÔI PHỤC CHECKPOINT"),field(d,"PDF NGUỒN",&a.source,Field::Source,!a.busy,true),field(d,"THƯ MỤC CHECKPOINT",&a.work,Field::Work,!a.busy,true),body_text(d,"Tạo sách mới: dùng đường dẫn thư mục chưa tồn tại. Tiếp tục: chọn thư mục đã có state.sqlite.").size(14),field(d,"FONT PDF",&a.font,Field::Font,!a.busy,true),field(d,"RUST BACKEND EXECUTABLE",&a.backend,Field::Backend,enabled,true),field(d,"MCP PORT",&a.port,Field::Port,enabled,false),row![btn(d,"ĐĂNG KÝ SÁCH",(!a.busy&&!a.source.is_empty()).then_some(Message::Init),true,false),btn(d,"KHÔI PHỤC",(!a.busy).then_some(Message::Refresh),false,false),btn(d,"LƯU CẤU HÌNH",Some(Message::SaveConfig),false,false)].spacing(8)].spacing(d.gap()).into(),
 Page::Appearance=>column![heading(d,"DESIGN STUDIO",48),body_text(d,"Import JSON hoặc Markdown có khối design-tokens. Theme được kiểm tra trước khi lưu; MCP và tác vụ dịch không bị khởi động lại."),iced::widget::pick_list(designs,Some(d),Message::ChangeDesign).font(d.body()),row![btn(d,"IMPORT THEME",Some(Message::ImportTheme),true,false),btn(d,"EXPORT JSON",matches!(d,Design::Custom(_)).then_some(Message::ExportTheme),false,false),btn(d,"XÓA THEME ĐANG CHỌN",matches!(d,Design::Custom(_)).then_some(Message::RemoveTheme),false,true)].spacing(8),body_text(d,format!("{} / 32 theme tùy chỉnh",a.themes.len())),editor,row![btn(d,"REVERSE DASHBOARD",Some(Message::ReverseLayout),false,false),btn(d,"RESET LAYOUT",Some(Message::ResetLayout),false,false)].spacing(8),container(column![heading(d,"PREVIEW / XEM TRƯỚC",32),body_text(d,"Văn bản tiếng Việt — 0123456789"),body_text(d,"Mẫu trạng thái / SAMPLE ONLY").font(d.mono()),row![btn(d,"PRIMARY",Some(Message::Navigate(Page::Appearance)),true,false),btn(d,"SECONDARY",Some(Message::Navigate(Page::Appearance)),false,false),btn(d,"DISABLED",None,false,false)].spacing(8),text_input("Sample input","Theme preview").font(d.body()).padding(12).style(move |_,s|d.input(s))].spacing(d.gap())).padding(24).width(Length::Fill).style(move |_|d.panel(true)),body_text(d,"Mẫu: designs/runtime-example.json và designs/runtime-example.md. Đổi tên trong file khi import một bản khác. Font cần có trên máy; không tải font từ mạng.").size(14)].spacing(d.gap()).into(),
 Page::Engine=>column![heading(d,"AI ENGINE",48),iced::widget::pick_list(Engine::ALL.to_vec(),Some(a.engine.engine),Message::ChooseEngine),body_text(d,if a.engine.engine==Engine::Workspace{"Use MCP and Workspace schedules. No API key."}else{"Direct translation sends book text to selected provider. No automatic fallback."}),components::input(d,"Model ID",&a.engine.model,Message::Model),components::input(d,"Ollama base URL",&a.engine.local_url,Message::LocalUrl),components::input(d,"Chunk limit (blank = entire book)",&a.engine.max_chunks,Message::ChunkLimit),body_text(d,format!("Credential: {}",a.engine.engine.key().unwrap_or("Not required"))),body_text(d,if a.worker.is_some(){"TRANSLATION RUNNING"}else{"TRANSLATION IDLE"}),row![btn(d,"START TRANSLATION",(enabled&&a.engine.engine!=Engine::Workspace).then_some(Message::StartTranslation),true,false),btn(d,"STOP",a.worker.is_some().then_some(Message::StopTranslation),false,true),btn(d,"SAVE",Some(Message::SaveEngine),false,false)].spacing(8),body_text(d,"Logs: logs/translation.log. Start again to resume saved chunks.")].spacing(d.gap()).into(),
 Page::Help=>column![heading(d,"HƯỚNG DẪN",48),body_text(d,"01 / Build Cargo workspace và cài fonts theo README.").size(18),body_text(d,"02 / Đăng ký sách hoặc mở checkpoint trong Cấu hình.").size(18),body_text(d,"03 / Cấu hình OAuth theo README, khởi động MCP và Ngrok hoặc Cloudflare Named. Chỉ copy URL sau khi xác minh.").size(18),body_text(d,"04 / Thêm MCP vào Workspace Agent và cấu hình lịch chạy nếu được cấp quyền.").size(18),body_text(d,"05 / Theo dõi số khối đã lưu. MCP không tự kích hoạt ChatGPT và không bỏ qua hạn mức Workspace.").size(18),btn(d,"SAO CHÉP AGENT INSTRUCTIONS",Some(Message::CopyInstructions),true,false)].spacing(24).into()
 };
 let status=container(column![body_text(d,if a.busy{"ĐANG XỬ LÝ"}else if a.error{"LỖI"}else{"NHẬT KÝ TRẠNG THÁI"}).font(d.head()).size(14),body_text(d,&a.notice).size(14)].spacing(4)).padding(16).width(Length::Fill).style(move |_|if a.error{d.panel(false)}else{d.inverse()});
 container(column![nav,scrollable(container(body).padding(24).width(Length::Fill)).height(Length::Fill),status].spacing(8)).padding(8).width(Length::Fill).height(Length::Fill).style(move |_|iced::widget::container::Style{background:Some(d.background().into()),text_color:Some(d.ink()),..Default::default()}).into()
}
