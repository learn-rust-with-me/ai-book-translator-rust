//! Desktop presentation. No API calls or process launches in view functions.
use super::{App, Message, Page, Field, Engine, Provider, resolve, catalog::{Entry, Filter}};
use iced_design_framework::{Design, components, professional as pro, layout::Section};
use iced::{widget::{button, column, container, image, pick_list, progress_bar, row, scrollable, text, text_input, Space}, Border, Color, ContentFit, Element, Length, Theme};
use std::time::Instant;

pub const SCROLL_ID: &str = "translator-content";
pub const COMMAND_ID: &str = "translator-command";

pub const PAGES: [(Page, &str); 6] = [
    (Page::Dashboard, "Tổng quan"), (Page::Setup, "Thư viện sách"),
    (Page::Engine, "Cấu hình AI"), (Page::Connection, "Kết nối MCP"),
    (Page::Appearance, "Giao diện"), (Page::Help, "Trợ giúp"),
];

/// Shared predicates for mouse actions and the keyboard command bar.
pub(crate) struct Available {
    pub idle: bool, pub register: bool, pub refresh: bool, pub build: bool, pub open_pdf: bool,
    pub start_worker: bool, pub start_tunnel: bool, pub change_provider: bool,
    pub edit_book: bool, pub batch_worker: bool,
}
impl Available {
    pub fn new(a: &App) -> Self {
        let idle = !a.busy && !a.catalog.batch_running && a.child.is_none() && a.worker.is_none();
        let edit_book = !a.busy && !a.catalog.batch_running && a.worker.is_none();
        let registered = resolve(&a.root, &a.work).join("config.json").is_file();
        let model_ready = !a.engine.model.trim().is_empty();
        let key_ready = a.engine.engine.key().map_or(true, |key| std::env::var(key).ok().is_some_and(|v| !v.trim().is_empty()));
        Self {
            idle, edit_book, register: edit_book && !a.source.trim().is_empty(), refresh: !a.busy,
            build: !a.busy && !a.catalog.batch_running && a.worker.is_none() && a.progress.as_ref().is_some_and(|p| p.total>0 && p.remaining==0 && !p.pdf_ready),
            open_pdf: a.progress.as_ref().is_some_and(|p|p.pdf_ready),
            start_worker: idle && registered && a.engine.engine!=Engine::Workspace && model_ready && key_ready && valid_limit(&a.engine.max_chunks),
            batch_worker: idle && !a.catalog.ready_selection().is_empty() && a.engine.engine!=Engine::Workspace && model_ready && key_ready && valid_limit(&a.engine.max_chunks),
            start_tunnel: a.child.is_some() && a.healthy && a.oauth && !a.tunnel.active(),
            change_provider: idle && !a.tunnel.active(),
        }
    }
}
fn valid_limit(s: &str) -> bool { s.trim().is_empty() || s.parse::<u64>().is_ok_and(|n| n>0) }

fn body<'a>(d: Design, value: impl Into<String>) -> iced::widget::Text<'a> {
    text(value.into()).font(d.body()).size(pro::ui().body_size).shaping(iced::widget::text::Shaping::Advanced)
}
fn muted<'a>(d: Design, value: impl Into<String>) -> iced::widget::Text<'a> {
    body(d,value).size(pro::ui().small_size).color(if d==Design::Professional { pro::color(&pro::ui().muted) } else { d.ink() })
}
fn title<'a>(d: Design, value: impl Into<String>) -> iced::widget::Text<'a> {
    body(d,value).font(d.head()).size(d.headline_size(48))
}
fn heading<'a>(d: Design, value: impl Into<String>) -> iced::widget::Text<'a> {
    body(d,value).font(d.head()).size(d.headline_size(32))
}
fn code<'a>(d: Design, value: impl Into<String>) -> iced::widget::Text<'a> { body(d,value).font(d.mono()).size(14) }
fn action<'a>(d: Design, label: &str, msg: Option<Message>, primary: bool, danger: bool) -> Element<'a,Message> {
    // The shared framework produces a 44-logical-pixel target; no icon-only buttons.
    components::action(d,label,msg,primary,danger)
}
fn panel<'a>(d: Design, content: impl Into<Element<'a,Message>>, emphasized: bool) -> Element<'a,Message> {
    container(content).padding(if d==Design::Professional { pro::ui().card_padding } else { d.gap() }).width(Length::Fill).style(move |_|d.panel(emphasized)).into()
}
fn status<'a>(d:Design,label:impl Into<String>,tone:Tone)->Element<'a,Message>{
    let (fg,bg) = if d==Design::Professional {
        let u=pro::ui();match tone {
            Tone::Success=>(d.success(),pro::color(&u.success_surface)),
            Tone::Warning=>(pro::color(&u.warning),pro::color(&u.warning_surface)),
            Tone::Error=>(iced_design_framework::runtime_design::rgb(pro::tokens().danger),pro::color(&u.danger_surface)),
            Tone::Neutral=>(d.ink(),pro::color(&u.info_surface)),
        }
    }else{(d.ink(),d.background())};
    container(body(d,label).size(14).color(fg)).padding([5,10]).style(move |_|container::Style{background:Some(bg.into()),border:Border{radius:if d==Design::RawBlock{0.0.into()}else{6.0.into()},..Border::default()},..Default::default()}).into()
}
#[derive(Clone,Copy)]enum Tone{Neutral,Success,Warning,Error}

fn choice<'a,T: Clone+PartialEq+ToString+'a>(d:Design, values:Vec<T>, selected:Option<T>, on_select:impl Fn(T)->Message+'a)->Element<'a,Message>{
    pick_list(values,selected,on_select).placeholder("Chọn một mục").font(d.body()).text_size(pro::ui().body_size)
        .padding([12,12]).width(Length::Fill)
        .style(move |theme: &Theme,s|{
            if d!=Design::Professional {return pick_list::default(theme,s)}
            let t=pro::tokens(); let u=pro::ui();
            pick_list::Style { text_color:d.ink(),placeholder_color:pro::color(&u.muted),handle_color:d.ink(),background:Color::WHITE.into(),border:Border{color:if s==pick_list::Status::Active {iced_design_framework::runtime_design::rgb(t.border)}else{pro::color(&u.focus)},width:if s==pick_list::Status::Opened{2.0}else{1.0},radius:(t.input_radius as f32).into()} }
        }).into()
}
fn labelled<'a>(d: Design,label: &str,help: &str,input: impl Into<Element<'a,Message>>)->Element<'a,Message>{
    column![body(d,label),input.into(),muted(d,help)].spacing(6).width(Length::Fill).into()
}
fn path_field<'a>(d:Design,label:&str,help:&str,value:&'a str,field:Field,enabled:bool,browse:bool)->Element<'a,Message>{
    let mut input=text_input("Nhập giá trị…",value).font(d.mono()).size(15).padding(pro::ui().input_padding).width(Length::Fill).style(move|_,s|d.input(s));
    if enabled{input=input.on_input(move|v|Message::Change(field,v));}
    let mut line=row![input].spacing(8).align_y(iced::Alignment::Center);
    if browse{line=line.push(action(d,"Duyệt…",enabled.then_some(Message::Pick(field)),false,false));}
    labelled(d,label,help,line)
}
fn text_field<'a>(d:Design,label:&str,help:&str,value:&'a str,enabled:bool,on_input:impl Fn(String)->Message+'a)->Element<'a,Message>{
    let mut input=text_input("Nhập giá trị…",value).font(d.body()).size(pro::ui().body_size).padding(pro::ui().input_padding).width(Length::Fill).style(move|_,s|d.input(s));
    if enabled{input=input.on_input(on_input);}
    labelled(d,label,help,input)
}
fn book_key(a:&App)->Option<String>{resolve(&a.root,&a.work).file_name().map(|v|v.to_string_lossy().into_owned()).filter(|v|a.books.contains(v))}
fn book_select<'a>(a:&'a App, av:&Available)->Element<'a,Message>{
    let d=a.design;
    if !av.edit_book || a.books.is_empty(){return muted(d,if a.books.is_empty(){"Chưa phát hiện sách trong thư viện. Đăng ký PDF trong Thư viện sách.".to_owned()}else{format!("Sách đang chọn: {} (đang xử lý)",book_key(a).unwrap_or_else(||a.work.clone()))}).into()}
    labelled(d,"Sách trong thư viện","Chọn sách để khôi phục checkpoint riêng.",choice(d,a.books.clone(),book_key(a),Message::SelectBook))
}
fn metric<'a>(d:Design,label:&str,value:impl Into<String>)->Element<'a,Message>{
    panel(d,column![muted(d,label),code(d,value).size(pro::ui().metric_size)].spacing(6),false)
}
fn progress<'a>(a:&'a App, av:&Available)->Element<'a,Message>{
    let d=a.design;
    let p=a.progress.as_ref();
    let percent=p.filter(|v|v.total>0).map(|v|(v.completed as f32/v.total as f32*100.0).clamp(0.0,100.0));
    let phase=if a.worker.is_some(){("Worker đang dịch",Tone::Success)}else if p.is_some_and(|v|v.pdf_ready){("PDF đã sẵn sàng",Tone::Success)}else if p.is_some_and(|v|v.total>0 && v.remaining==0){("Đã lưu đủ bản dịch",Tone::Success)}else if a.healthy&&a.engine.engine==Engine::Workspace{("MCP sẵn sàng • chờ Agent",Tone::Neutral)}else if p.is_none(){("Chưa đọc checkpoint",Tone::Neutral)}else{("Đang chờ",Tone::Neutral)};
    let mut content=column![row![heading(d,"Tiến trình dịch"),Space::with_width(Length::Fill),status(d,phase.0,phase.1)].align_y(iced::Alignment::Center),
        body(d,book_key(a).unwrap_or_else(||"Chưa chọn sách đã đăng ký".into())),
        row![code(d,percent.map(|v|format!("{v:.1}%")).unwrap_or_else(||"—".into())).size(40),Space::with_width(Length::Fill),muted(d,"Tính theo khối văn bản")].align_y(iced::Alignment::Center)].spacing(12);
    if let Some(value)=percent{
        content=content.push(progress_bar(0.0..=100.0,value).height(pro::ui().progress_height as f32).style(move|theme|if d==Design::Professional{iced::widget::progress_bar::Style{background:pro::color(&pro::ui().disabled_surface).into(),bar:d.primary().into(),border:Border{color:iced_design_framework::runtime_design::rgb(pro::tokens().border),width:1.0,radius:6.0.into()}}}else{iced::widget::progress_bar::primary(theme)}));
    }
    let display=|v:Option<u64>|v.map(|v|v.to_string()).unwrap_or_else(||"—".into());
    content=content.push(row![metric(d,"Tổng khối",display(p.map(|v|v.total))),metric(d,"Đã lưu",display(p.map(|v|v.completed))),metric(d,"Còn lại",display(p.map(|v|v.remaining)))].spacing(12));
    let buttons=if a.worker.is_some()||a.catalog.batch_running{row![action(d,"Dừng dịch",Some(Message::StopTranslation),false,true),action(d,"Làm mới (F5)",av.refresh.then_some(Message::Refresh),false,false)]}else{row![action(d,"Cấu hình AI",Some(Message::Navigate(Page::Engine)),true,false),action(d,"Làm mới (F5)",av.refresh.then_some(Message::Refresh),false,false)]};
    panel(d,content.push(buttons.spacing(8)),true)
}
fn mcp_summary<'a>(a:&'a App)->Element<'a,Message>{let d=a.design;panel(d,column![heading(d,"MCP Server"),status(d,if a.healthy{"Local đã phản hồi"}else if a.child.is_some(){"Đang xác minh"}else{"Chưa kết nối"},if a.healthy{Tone::Success}else{Tone::Neutral}),code(d,format!("127.0.0.1:{}",a.port)),action(d,"Mở kết nối MCP",Some(Message::Navigate(Page::Connection)),false,false)].spacing(10),false)}
fn tunnel_summary<'a>(a:&'a App)->Element<'a,Message>{let d=a.design;panel(d,column![heading(d,"Public HTTPS"),status(d,if a.tunnel.verified{"HTTPS đã xác minh"}else if a.tunnel.active(){"Đang xác minh / retry"}else{"Tunnel chưa chạy"},if a.tunnel.verified{Tone::Success}else{Tone::Neutral}),body(d,a.config.provider.to_string()),action(d,"Quản lý tunnel",Some(Message::Navigate(Page::Connection)),false,false)].spacing(10),false)}
fn pdf_panel<'a>(a:&'a App,av:&Available)->Element<'a,Message>{let d=a.design;panel(d,column![heading(d,"Xuất bản PDF"),body(d,if av.open_pdf{"book_vi.pdf đã được tạo."}else if av.build{"Đã lưu đủ các khối. Có thể tạo PDF."}else{"Chỉ xuất khi toàn bộ khối đã được lưu thành công."}),row![action(d,"Xuất PDF",av.build.then_some(Message::Build),true,false),action(d,"Mở PDF",av.open_pdf.then_some(Message::OpenPdf),false,false)].spacing(8),muted(d,"Bản dịch và checkpoint được lưu trong thư mục riêng của sách.")].spacing(12),false)}
fn dashboard<'a>(a:&'a App,av:&Available)->Element<'a,Message>{
    let d=a.design;
    let mut content=column![title(d,"Tổng quan"),muted(d,"Theo dõi công việc dịch và các kết nối trong một không gian."),row![body(d,format!("AI: {}",a.engine.engine)),Space::with_width(Length::Fill),action(d,"+ Đăng ký sách",Some(Message::Navigate(Page::Setup)),true,false)].align_y(iced::Alignment::Center),book_select(a,av)].spacing(d.gap());
    // Preserve the user's existing dashboard layout. Adjacent connection sections
    // share a row at the minimum supported desktop width.
    let mut iter=a.layout.sections.iter().peekable();
    while let Some(section)=iter.next(){
        match section {
            Section::Progress=>content=content.push(progress(a,av)),
            Section::Pdf=>content=content.push(pdf_panel(a,av)),
            Section::Mcp if iter.peek().copied()==Some(&Section::Tunnel)=>{iter.next();content=content.push(row![mcp_summary(a),tunnel_summary(a)].spacing(12));},
            Section::Tunnel if iter.peek().copied()==Some(&Section::Mcp)=>{iter.next();content=content.push(row![tunnel_summary(a),mcp_summary(a)].spacing(12));},
            Section::Mcp=>content=content.push(mcp_summary(a)),
            Section::Tunnel=>content=content.push(tunnel_summary(a)),
        }
    } content.into()
}
fn cover_view<'a>(a:&'a App,e:&'a Entry)->Element<'a,Message>{
    let d=a.design;
    let art:Element<'a,Message>=if let Some(path)=&e.cover{
        image(image::Handle::from_path(path.clone())).width(Length::Fixed(pro::ui().library_cover_width as f32)).height(Length::Fixed(pro::ui().library_cover_height as f32)).content_fit(ContentFit::Contain).into()
    }else{
        let label=if a.catalog.cover_errors.contains_key(&e.key){"Không có bìa"}else{"Đang chờ bìa"};
        column![code(d,"PDF").size(24),muted(d,label)].spacing(8).align_x(iced::Alignment::Center).into()
    };
    container(art).width(Length::Fill).height(Length::Fixed(pro::ui().library_cover_area as f32)).align_x(iced::alignment::Horizontal::Center).align_y(iced::alignment::Vertical::Center).style(move |_|container::Style{background:Some(d.background().into()),..Default::default()}).into()
}
fn book_tile<'a>(a:&'a App,e:&'a Entry,av:&Available)->Element<'a,Message>{
    let d=a.design;let selected=a.catalog.selected.contains(&e.key);let active=book_key(a).as_deref()==Some(e.key.as_str());
    let running=active&&a.worker.is_some();let queued=a.catalog.batch.iter().any(|k|k==&e.key);
    let (phase,tone)=if running{("Worker đang chạy",Tone::Success)}else if queued{("Trong hàng đợi",Tone::Neutral)}else if a.catalog.worker_errors.contains_key(&e.key){("Dịch gặp lỗi",Tone::Error)}else{match &e.progress{Err(_)=>("Lỗi checkpoint",Tone::Error),Ok(p) if p.pdf_ready=>("PDF đã sẵn sàng",Tone::Success),Ok(p) if p.total>0&&p.remaining==0=>("Chờ xuất PDF",Tone::Success),Ok(p) if p.completed==0=>("Chưa dịch",Tone::Neutral),Ok(_)=>("Đã lưu một phần",Tone::Neutral)}};
    let mut details=column![
        action(d,if selected{"✓ Đã chọn — Bỏ chọn"}else{"Chọn sách"},Some(Message::SelectCatalog(e.key.clone(),!selected)),selected,false),
        cover_view(a,e),body(d,&e.title).size(16).font(d.head()),status(d,phase,tone),
        muted(d,if active{"Checkpoint đang chọn"}else{"Checkpoint riêng"}),
    ].spacing(8).width(Length::Fill);
    if let Ok(p)=&e.progress {
        let pct=if p.total>0{(100.0*p.completed as f32/p.total as f32).clamp(0.0,100.0)}else{0.0};
        details=details.push(code(d,format!("{pct:.1}%")).size(22)).push(progress_bar(0.0..=100.0,pct).height(12.0).style(move|theme|if d==Design::Professional{iced::widget::progress_bar::Style{background:pro::color(&pro::ui().disabled_surface).into(),bar:d.primary().into(),border:Border{color:iced_design_framework::runtime_design::rgb(pro::tokens().border),width:1.0,radius:6.0.into()}}}else{iced::widget::progress_bar::primary(theme)})).push(muted(d,format!("{} / {} khối · {} còn lại",p.completed,p.total,p.remaining)));
    }else if let Err(e)=&e.progress {details=details.push(muted(d,format!("Không đọc được tiến độ: {e}")));}
    if let Some(err)=a.catalog.worker_errors.get(&e.key){details=details.push(muted(d,err));}
    if let Some(err)=a.catalog.cover_errors.get(&e.key){details=details.push(muted(d,format!("Bìa PDF: {err}")));}
    let ready=e.progress.as_ref().is_ok_and(|p|p.pdf_ready);
    details=details.push(row![action(d,"Mở gốc",e.pdf(false).is_file().then_some(Message::OpenBook(e.key.clone(),false)),false,false),action(d,"Mở dịch",ready.then_some(Message::OpenBook(e.key.clone(),true)),false,false)].spacing(6))
        .push(action(d,"Xem checkpoint",av.edit_book.then_some(Message::SelectBook(e.key.clone())),false,false));
    container(details).padding(if d==Design::Professional{pro::ui().library_card_padding}else{d.gap()}).width(Length::Fixed(pro::ui().library_card_width as f32)).style(move |_|d.panel(selected||active)).into()
}
fn library<'a>(a:&'a App,av:&Available)->Element<'a,Message>{
    let d=a.design;let c=&a.catalog;
    let all=c.items.len();let finished=c.items.iter().filter(|e|e.progress.as_ref().is_ok_and(|p|p.pdf_ready)).count();let selected=c.selected.len();
    let mut content=column![title(d,"Thư viện sách"),muted(d,format!("{all} sách · {finished} PDF hoàn thành · {selected} đã chọn")),
        row![action(d,"+ Thêm nhiều PDF",av.edit_book.then_some(Message::PickMany),true,false),action(d,"Làm mới (F5)",av.refresh.then_some(Message::Refresh),false,false)].spacing(8),
        row![container(text_field(d,"Tìm sách","Theo tên tệp hoặc checkpoint.",&c.query,true,Message::CatalogQuery)).width(Length::FillPortion(2)),container(labelled(d,"Bộ lọc","Theo trạng thái PDF.",choice(d,Filter::ALL.to_vec(),Some(c.filter),Message::CatalogFilter))).width(Length::FillPortion(1))].spacing(12),
        row![action(d,"Chọn tất cả theo lọc",(!c.filtered().is_empty()).then_some(Message::SelectAllCatalog),false,false),action(d,"Bỏ chọn tất cả",(!c.selected.is_empty()).then_some(Message::ClearCatalogSelection),false,false)].spacing(8),
        muted(d,format!("Đã chọn {selected} sách trên mọi trang · {} đủ điều kiện chạy. Tiến độ theo khối văn bản.",c.ready_selection().len())),
    ].spacing(10);
    if !c.import_summary.is_empty(){let mut report=column![body(d,&c.import_summary)].spacing(6);for e in &c.import_errors{report=report.push(muted(d,e));}content=content.push(panel(d,report,false));}
    if let Some(err)=&c.scan_error{content=content.push(status(d,format!("Lỗi đọc thư viện: {err}"),Tone::Error));}
    if c.batch_running||a.worker.is_some(){content=content.push(panel(d,column![body(d,format!("Worker đang xử lý: {} · {} sách chờ",book_key(a).unwrap_or_else(||a.work.clone()),c.batch.len())),action(d,"Dừng dịch / hàng đợi",Some(Message::StopTranslation),false,true)].spacing(8),true));}
    else if a.engine.engine==Engine::Workspace{content=content.push(panel(d,column![body(d,"ChatGPT Workspace (MCP)"),muted(d,"Sao chép danh sách đã chọn cho Agent. MCP vẫn có thể thấy các sách đã đăng ký; nút này không tự kích hoạt ChatGPT."),action(d,"Sao chép danh sách cho Agent",(!c.selected.is_empty()).then_some(Message::CopySelected),true,false)].spacing(8),false));}
    else{content=content.push(panel(d,column![body(d,format!("Dịch bằng {} · {}",a.engine.engine,a.engine.model)),muted(d,if a.engine.max_chunks.trim().is_empty(){"Dịch lần lượt đến hết từng sách. Chỉ tự xuất PDF khi đã hoàn thành.".to_owned()}else{format!("Giới hạn {} khối cho MỖI sách trong lần chạy này. Kiểm tra cấu hình AI trước khi bắt đầu.",a.engine.max_chunks)}),row![action(d,"Dịch các sách đã chọn",av.batch_worker.then_some(Message::StartSelected),true,false),action(d,"Cấu hình AI",Some(Message::Navigate(Page::Engine)),false,false)].spacing(8)].spacing(8),false));}
    if !c.cover_errors.is_empty(){content=content.push(row![muted(d,"Một số bìa chưa tạo được. Cài PDFium theo README rồi thử lại.").width(Length::Fill),action(d,"Thử lại bìa",(!c.cover_busy).then_some(Message::RetryCovers),false,false)].spacing(8).align_y(iced::Alignment::Center));}
    let visible=c.visible();
    if visible.is_empty(){content=content.push(panel(d,column![heading(d,if c.scanning{"Đang đọc thư viện…"}else{"Không có sách phù hợp"}),muted(d,"Thêm PDF hoặc thay đổi bộ lọc. Sách không có lớp văn bản cần OCR trước khi đăng ký.")].spacing(8),false));}
    else{let mut cards=iced::widget::Row::new().spacing(pro::ui().library_grid_gap).width(Length::Fill);for e in visible{cards=cards.push(book_tile(a,e,av));}content=content.push(cards.wrap());}
    content=content.push(row![action(d,"Trang trước",(c.page>0).then_some(Message::CatalogPage(c.page.saturating_sub(1))),false,false),body(d,format!("Trang {} / {}",c.page+1,c.page_count())),action(d,"Trang sau",(c.page+1<c.page_count()).then_some(Message::CatalogPage(c.page+1)),false,false)].spacing(12).align_y(iced::Alignment::Center));
    content.push(panel(d,column![heading(d,"Checkpoint và cấu hình nâng cao"),muted(d,format!("Thư viện: {}",super::library_parent(a).display())),path_field(d,"Font xuất PDF","TTF hỗ trợ đầy đủ dấu tiếng Việt; dùng cho các sách mới.",&a.font,Field::Font,av.edit_book,true),path_field(d,"Thư mục checkpoint đang chọn","Thư viện là thư mục cha của checkpoint. Chọn checkpoint cũ hoặc dùng một đường dẫn sách mới.",&a.work,Field::Work,av.edit_book,true),path_field(d,"PDF nguồn (đăng ký từng sách theo đường dẫn cũ)","Tùy chọn. Thư mục checkpoint mới phải chưa tồn tại.",&a.source,Field::Source,av.edit_book,true),action(d,"Đăng ký một sách",av.register.then_some(Message::Init),false,false),path_field(d,"Rust backend executable","Build toàn bộ Cargo workspace trước khi chạy.",&a.backend,Field::Backend,av.idle,true),action(d,"Lưu cấu hình",Some(Message::SaveConfig),false,false)].spacing(12),false)).into()
}
fn ai_engine<'a>(a:&'a App,av:&Available)->Element<'a,Message>{let d=a.design;let engine=a.engine.engine;let editable=a.worker.is_none()&&!a.catalog.batch_running;let key=engine.key();let key_present=key.map_or(true,|k|std::env::var(k).ok().is_some_and(|s|!s.trim().is_empty()));let mut form=column![heading(d,"Nhà cung cấp mô hình"),if editable{choice(d,Engine::ALL.to_vec(),Some(engine),Message::ChooseEngine)}else{body(d,engine.to_string()).into()}].spacing(12);
    if engine==Engine::Workspace {form=form.push(body(d,"Dùng ChatGPT Workspace qua MCP. Việc tự động chạy nhiều phiên phụ thuộc lịch Agent và quyền Workspace.")).push(action(d,"Thiết lập MCP",Some(Message::Navigate(Page::Connection)),true,false));}
    else {form=form.push(text_field(d,"Model ID","Nhập ID model thực tế được máy chủ hoặc tài khoản hỗ trợ.",&a.engine.model,editable,Message::Model));if engine==Engine::Ollama{form=form.push(text_field(d,"Ollama base URL","Ví dụ: http://127.0.0.1:11434. Dùng máy chủ bạn tin cậy.",&a.engine.local_url,editable,Message::LocalUrl));}
        if let Some(k)=key{form=form.push(body(d,format!("Biến môi trường: {k}"))).push(status(d,if key_present{"Đã thiết lập biến môi trường (chưa xác thực API)"}else{"Thiếu API key — đặt biến môi trường rồi mở lại ứng dụng"},if key_present{Tone::Neutral}else{Tone::Warning})).push(muted(d,"Văn bản sách sẽ được gửi đến nhà cung cấp này. Không lưu hoặc hiển thị giá trị API key."));}
        form=form.push(text_field(d,"Giới hạn khối mỗi lần chạy","Nhập số dương để thử; để trống để dịch toàn bộ sách.",&a.engine.max_chunks,editable,Message::ChunkLimit));if !valid_limit(&a.engine.max_chunks){form=form.push(status(d,"Giới hạn không hợp lệ; nhập số nguyên dương hoặc để trống.",Tone::Error));}
        form=form.push(row![action(d,"Bắt đầu dịch",av.start_worker.then_some(Message::StartTranslation),true,false),action(d,"Dừng dịch",(a.worker.is_some()||a.catalog.batch_running).then_some(Message::StopTranslation),false,true)].spacing(8));
        if !resolve(&a.root,&a.work).join("config.json").is_file(){form=form.push(muted(d,"Cần đăng ký sách trước khi bắt đầu dịch."));}else if a.child.is_some(){form=form.push(muted(d,"Dừng MCP trước khi chạy worker trực tiếp trên cùng checkpoint."));}
    }
    column![title(d,"Cấu hình AI"),muted(d,"Chọn cách dịch phù hợp với hạ tầng, quyền truy cập và ngân sách."),panel(d,form.push(action(d,"Lưu cấu hình AI",Some(Message::SaveEngine),false,false)),true),panel(d,column![heading(d,"Trạng thái worker"),status(d,if a.worker.is_some(){"Đang chạy"}else{"Không chạy"},if a.worker.is_some(){Tone::Success}else{Tone::Neutral}),muted(d,"Xem logs/translation.log nếu gặp lỗi. Chạy lại để tiếp tục những khối chưa lưu.")].spacing(12),false)].spacing(d.gap()).into()
}
fn connection<'a>(a:&'a App,av:&Available)->Element<'a,Message>{let d=a.design;
    let mcp=if a.healthy{"Local MCP đã phản hồi"}else if a.child.is_some(){"Đang khởi động / chưa phản hồi"}else{"MCP chưa chạy"};
    let tunnel=if a.tunnel.verified{"Public HTTPS đã xác minh".into()}else if let Some(t)=a.tunnel.retry_at{format!("Retry {}/5 — {} giây",a.tunnel.attempt,t.saturating_duration_since(Instant::now()).as_secs())}else if a.tunnel.active(){"Đang xác minh HTTPS".into()}else{"Tunnel chưa chạy".into()};
    let providers=if av.change_provider{choice(d,vec![Provider::Ngrok,Provider::Cloudflare,Provider::Quick],Some(a.config.provider),Message::Provider)}else{body(d,a.config.provider.to_string()).into()};
    column![title(d,"Kết nối MCP"),muted(d,"Chỉ cần màn hình này nếu sử dụng ChatGPT Workspace."),
        panel(d,column![heading(d,"1. MCP Server cục bộ"),status(d,mcp,if a.healthy{Tone::Success}else{Tone::Neutral}),path_field(d,"Port MCP","Chỉ lắng nghe trên loopback.",&a.port,Field::Port,av.idle,false),body(d,"Local MCP URL"),row![code(d,format!("http://127.0.0.1:{}/mcp",a.port)).width(Length::Fill),action(d,"Sao chép URL",Some(Message::CopyMcp),false,false)].align_y(iced::Alignment::Center).spacing(8),muted(d,"Địa chỉ local không dùng trực tiếp trong ChatGPT."),row![action(d,"Khởi động MCP",av.idle.then_some(Message::Start),true,false),action(d,"Dừng MCP",a.child.is_some().then_some(Message::Stop),false,true),action(d,"Kiểm tra",(!a.probe_busy).then_some(Message::TestMcp),false,false)].spacing(8)].spacing(12),false),
        panel(d,column![heading(d,"2. Bảo mật và Tunnel Manager"),status(d,if a.oauth{if a.pending{"OAuth đang chờ URL — công cụ bị khóa"}else{"OAuth bắt buộc — không đồng nghĩa đăng nhập đã thành công"}}else{"Local only — không được mở tunnel"},if a.oauth&&!a.pending{Tone::Success}else{Tone::Warning}),status(d,tunnel,if a.tunnel.verified{Tone::Success}else{Tone::Neutral}),labelled(d,"Tunnel Provider","Dừng MCP và tunnel trước khi thay đổi provider.",providers),path_field(d,"Public HTTPS URL","Ngrok và Quick có thể tự phát hiện URL; Named cần URL đã cấu hình.",&a.public_url,Field::PublicUrl,av.idle&&a.config.provider!=Provider::Quick,false),row![body(d,format!("Retry có giới hạn: {}",if a.config.retry{"Bật"}else{"Tắt"})),action(d,if a.config.retry{"Tắt retry"}else{"Bật retry"},Some(Message::Retry(!a.config.retry)),false,false)].align_y(iced::Alignment::Center).spacing(8),row![action(d,"Khởi động tunnel",av.start_tunnel.then_some(Message::StartTunnel),true,false),action(d,"Dừng tunnel",a.tunnel.active().then_some(Message::StopTunnel),false,true)].spacing(8),row![action(d,"Sao chép HTTPS",a.tunnel.verified.then_some(Message::CopyPublic),false,false),action(d,"Test local + public",(!a.probe_busy).then_some(Message::TestMcp),false,false)].spacing(8),muted(d,&a.connection),action(d,"Lưu cấu hình",Some(Message::SaveConfig),false,false)].spacing(12),true)].spacing(d.gap()).into()
}
fn appearance<'a>(a:&'a App)->Element<'a,Message>{let d=a.design;let designs=Design::ALL.into_iter().chain(a.themes.iter().copied().map(Design::Custom)).collect();let editor:Element<'a,Message>=if let Design::Custom(t)=d {column![body(d,format!("Bo góc: {}px",t.card_radius)),iced::widget::slider(0..=64,t.card_radius,Message::EditRadius),body(d,format!("Khoảng cách: {}px",t.gap)),iced::widget::slider(4..=48,t.gap,Message::EditGap)].spacing(8).into()}else{muted(d,"Import bản sao theme có tên khác để chỉnh token lúc chạy.").into()};
    column![title(d,"Giao diện"),muted(d,"Đổi theme không ảnh hưởng đến tiến trình dịch hoặc kết nối."),panel(d,column![heading(d,"Design System"),choice(d,designs,Some(d),Message::ChangeDesign),muted(d,"Translator Professional là giao diện mặc định được kiểm tra tương phản. Theme cũ và theme import không mặc nhiên đạt AA."),row![action(d,"Import theme",Some(Message::ImportTheme),true,false),action(d,"Xuất JSON",(matches!(d,Design::Custom(_))||d==Design::Professional).then_some(Message::ExportTheme),false,false),action(d,"Xóa theme",matches!(d,Design::Custom(_)).then_some(Message::RemoveTheme),false,true)].spacing(8),muted(d,format!("{} / 32 theme tùy chỉnh",a.themes.len())),editor].spacing(12),false),panel(d,column![heading(d,"Bố cục dashboard"),row![action(d,"Đảo thứ tự",Some(Message::ReverseLayout),false,false),action(d,"Khôi phục mặc định",Some(Message::ResetLayout),false,false)].spacing(8)].spacing(12),false),panel(d,column![heading(d,"Xem trước component"),body(d,"Văn bản tiếng Việt • 0123456789"),status(d,"Đã hoàn thành — ví dụ",Tone::Success),status(d,"Cần kiểm tra — ví dụ",Tone::Warning),status(d,"Lỗi kết nối — ví dụ",Tone::Error),row![action(d,"Primary",Some(Message::Navigate(Page::Appearance)),true,false),action(d,"Secondary",Some(Message::Navigate(Page::Appearance)),false,false),action(d,"Disabled",None,false,false)].spacing(8)].spacing(12),true)].spacing(d.gap()).into()
}
fn help<'a>(a:&'a App)->Element<'a,Message>{let d=a.design;column![title(d,"Trợ giúp"),panel(d,column![heading(d,"Bắt đầu nhanh"),body(d,"1. Đăng ký PDF hoặc chọn checkpoint trong Thư viện sách."),body(d,"2. Chọn Ollama, OpenAI, Gemini hoặc Claude trong Cấu hình AI. Hoặc dùng MCP nếu có quyền Workspace."),body(d,"3. Theo dõi tiến trình theo khối; PDF chỉ xuất khi hoàn thành."),action(d,"Sao chép Agent Instructions",Some(Message::CopyInstructions),false,false)].spacing(12),false),panel(d,column![heading(d,"Bàn phím"),body(d,"Alt+1…6: chuyển mục; F1: trợ giúp; F5: làm mới; Tab / Shift+Tab: chuyển trường nhập; Ctrl+K: chọn ô lệnh."),muted(d,"Nhập một lệnh và nhấn Enter. Đây là lệnh nội bộ, không phải terminal và không thực thi shell."),code(d,super::commands::HELP),muted(d,"Không nhập API key hoặc bí mật vào ô lệnh.")].spacing(12),false)].spacing(d.gap()).into()}

pub fn view(a:&App)->Element<'_,Message>{
    let d=a.design;let u=pro::ui();let av=Available::new(a);
    let mut nav=column![heading(d,"Book Translator"),muted(d,"DESKTOP / v0.6.2"),Space::with_height(12)].spacing(6);
    for (i,(page,label)) in PAGES.iter().copied().enumerate(){
        let selected=a.page==page;
        nav=nav.push(button(row![body(d,label).width(Length::Fill),body(d,format!("Alt+{}",i+1)).size(u.small_size)].align_y(iced::Alignment::Center).spacing(6)).width(Length::Fill).height(u.button_height as f32).padding([8,10]).style(move|_,s|{let mut style=d.button(selected,false,s);if selected{style=d.button(true,false,s);} style}).on_press(Message::Navigate(page)));
    }
    nav=nav.push(Space::with_height(16)).push(muted(d,"Phiên dịch giữ checkpoint")).push(muted(d,"Ctrl+K: lệnh bàn phím"));
    let sidebar=container(scrollable(nav).height(Length::Fill)).width(u.sidebar_width as f32).height(Length::Fill).padding(16).style(move |_|d.panel(false));
    let page=match a.page{Page::Dashboard=>dashboard(a,&av),Page::Setup=>library(a,&av),Page::Engine=>ai_engine(a,&av),Page::Connection=>connection(a,&av),Page::Appearance=>appearance(a),Page::Help=>help(a)};
    let command=column![muted(d,"Lệnh bàn phím (Ctrl+K) — nhập help để xem các lệnh"),row![text_input("Ví dụ: refresh hoặc ai ollama",&a.command).id(COMMAND_ID).font(d.body()).size(u.body_size).padding(u.input_padding).on_input(Message::CommandInput).on_submit(Message::RunCommand).style(move|_,s|d.input(s)),action(d,"Thực hiện",(!a.command.trim().is_empty()).then_some(Message::RunCommand),false,false)].spacing(8)].spacing(4);
    let notice=if a.error {Tone::Error}else if a.busy{Tone::Warning}else{Tone::Neutral};
    let banner=panel(d,column![status(d,if a.error{"Lỗi"}else if a.busy{"Đang xử lý"}else{"Thông báo hệ thống"},notice),body(d,&a.notice).size(14)].spacing(6),false);
    let content=column![command,scrollable(container(column![banner,page].spacing(16)).width(Length::Fill).padding([8,4])).spacing(8).id(scrollable::Id::new(SCROLL_ID)).height(Length::Fill)].spacing(12);
    container(row![sidebar,container(content).padding(u.page_padding).width(Length::Fill).height(Length::Fill)].spacing(0)).width(Length::Fill).height(Length::Fill).style(move |_|container::Style{background:Some(d.background().into()),text_color:Some(d.ink()),..Default::default()}).into()
}
