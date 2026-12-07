# AI Book Translator v0.6.2 — Book Library & PDF Covers

Rust + Iced (Translator Professional, RawBlock, ShopVibe, Flip7, Verdana Health), Axum, SQLite, lopdf. Dịch sách Anh–Việt bằng ChatGPT Workspace qua MCP hoặc trực tiếp bằng Ollama, OpenAI, Gemini và Claude. Không cần Python. MCP và Ollama không cần OpenAI API key; các chế độ API cloud cần key riêng. MCP cung cấp nội dung và lưu bản dịch; ChatGPT thực hiện dịch. Tự tiếp tục qua nhiều phiên cần Workspace Agent có lịch chạy và quyền gọi công cụ phù hợp.

> **Trạng thái:** bản mã nguồn thử nghiệm. Chưa biên dịch hoặc chạy Rust trong môi trường đóng gói; chưa kiểm chứng kết nối OAuth/ChatGPT thực tế. Ngrok/cloudflared là executable bên ngoài được Rust điều khiển, không phải SDK tunnel nhúng. OAuth cần Authorization Server tương thích do bạn cung cấp. Không công khai sách thật khi chưa kiểm thử xác thực.

## Mới trong v0.6.2 — Thư viện nhiều sách

### Bắt đầu nhanh (Windows, VS Code)

1. Giải nén bản mới vào thư mục riêng. Sao lưu và chép `work/` cũ sang thư mục mới hoặc chọn đúng thư mục checkpoint cũ. Không xóa `state.sqlite`, `config.json`, `source.pdf` hoặc `font.ttf`.
2. Chạy `cargo check --workspace`, `cargo build --workspace`, `cargo test --workspace`, sau đó `cargo run -p translator-desktop`. Nếu cấu hình cũ trỏ đến executable của phiên bản cũ, đổi **Rust backend executable** trong thư viện hoặc dùng cấu hình mới.
3. Mở **Thư viện sách** (Alt+2), kiểm tra Font xuất PDF trong cấu hình nâng cao. Bấm **+ Thêm nhiều PDF**, chọn các sách bằng Ctrl/Shift và nhấn Open. Các sách được đăng ký tuần tự, ở background thread. Kết quả thêm mới, trùng nội dung và lỗi đăng ký được hiển thị riêng.
4. Các sách đã đăng ký hiện dưới dạng lưới bìa, tự xuống hàng theo chiều rộng cửa sổ, tối đa 12 thẻ mỗi trang. Chọn các thẻ cần xử lý. Tìm theo tên, lọc sách chưa có PDF, đã xuất PDF hoặc lỗi checkpoint. Chọn tất cả theo lọc chọn **mọi trang** phù hợp; Bỏ chọn tất cả xóa cả lựa chọn ngoài trang đang xem.
5. Chọn **Xem checkpoint** để đưa cuốn sách đó lên Tổng quan; **Mở gốc** hoặc **Mở dịch** để mở bằng trình đọc PDF của hệ điều hành. Mở bản dịch chỉ khả dụng khi `book_vi.pdf` tồn tại.

### Hiển thị bìa thật của PDF — PDFium

Rust gọi `pdfium-render` (0.8.35) để render trang đầu của `source.pdf`, kể cả trang có hình minh họa và chữ. Không dùng hình bìa trực tuyến, không dùng AI, không có mã Python. Thư viện này cần một binary PDFium native tương thích ở runtime; không cần để build mã nguồn.

Windows 64-bit:

- Tải từ [PDFium binaries, API build 7350](https://github.com/bblanchon/pdfium-binaries/releases/tag/chromium%2F7350), chọn `pdfium-win-x64.tgz`. Giải nén bằng 7-Zip hoặc `tar -xf pdfium-win-x64.tgz`.
- Sao chép `bin/pdfium.dll` vào thư mục `native/` tại gốc project. Hoặc đặt `BOOK_PDFIUM_LIBRARY` bằng đường dẫn tuyệt đối đến DLL đáng tin cậy.
- Mở lại GUI, vào Thư viện sách; nếu trước đó báo thiếu renderer, bấm **Thử lại bìa**. Nếu đã tạo cache nhưng cần tạo lại, đóng GUI và chỉ xóa `cover-v1.png` của sách đó.

Linux: tải bản tương thích với kiến trúc máy, đặt `lib/libpdfium.so` thành `native/libpdfium.so`. macOS: đặt `libpdfium.dylib` vào `native/`. Có thể dùng biến môi trường `BOOK_PDFIUM_LIBRARY` với đường dẫn tuyệt đối cho cả ba hệ điều hành. Chỉ cài native library từ nguồn tin cậy, dùng bản được duy trì tương thích và chỉ mở PDF đáng tin cậy. ZIP là mã nguồn, không kèm DLL. Nếu thiếu native library hoặc PDF không render được, ứng dụng hiện placeholder và lỗi rõ ràng; thư viện, SQLite và dịch vẫn dùng được.

Bìa được tạo ở background, tối đa ba sách mỗi lượt, với kích thước render giới hạn 360 x 520 pixel; chỉ tạo bìa của trang thư viện hiện đang xem. Ảnh lưu ở `work/<book_key>/cover-v1.png`. Hệ thống không thay thế hoặc sửa PDF gốc.

### Dịch nhiều sách và tiến độ

- Mỗi thẻ có số khối đã lưu, tổng số khối, số còn lại và phần trăm. Dữ liệu được đọc read-only từ SQLite ở background mỗi chu kỳ khoảng 3 giây (có thể lâu hơn khi DB bận); không phải số trang. Trạng thái phân biệt chưa dịch, đã lưu một phần, trong hàng đợi, worker đang chạy, chờ xuất PDF, PDF sẵn sàng, lỗi. MCP chỉ cung cấp tiến độ đã lưu, không có telemetry xác nhận Agent đang dịch.
- Với Ollama, OpenAI, Gemini hoặc Claude: chọn provider/model ở Cấu hình AI, chọn các thẻ rồi bấm **Dịch các sách đã chọn**. Dừng MCP trước. Worker dịch tuần tự theo thứ tự thư viện, mỗi cuốn giữ checkpoint riêng; bỏ qua sách đã xuất PDF hoặc checkpoint lỗi. Giới hạn khối áp dụng cho từng sách; để trống nếu muốn dịch hết. Hàng đợi dừng khi có lỗi; bấm dừng sẽ hủy hàng đợi và tiến trình hiện tại. Bản dịch đã commit được giữ. Danh sách hàng đợi chỉ lưu trong RAM, khi mở lại ứng dụng chọn sách và chạy tiếp. Không chạy thêm worker từ terminal/MCP trên cùng checkpoint: chưa có khóa liên tiến trình.
- Với ChatGPT Workspace: chọn sách, bấm **Sao chép danh sách cho Agent** và dán vào Agent đã kết nối MCP. Lựa chọn không tự giới hạn quyền của MCP, không tự kích hoạt ChatGPT. Lịch chạy vẫn tùy quyền Workspace.
- Sách đã tồn tại được phát hiện theo SHA-256 (`book_id`), giữ nguyên checkpoint. Sách mới có `source_name` trong config và key riêng dựa trên tên + hash. Sách cũ không có metadata này hiển thị theo key cũ. Nếu file không có lớp văn bản, PDF mã hóa hoặc parser/font lỗi, đăng ký thất bại và hiển thị thông báo; chưa có OCR, không tự bỏ qua trang scan. Mỗi checkpoint hợp lệ nằm trực tiếp dưới thư mục cha của `work` đang chọn.

Cấu trúc ví dụ:

```text
work/
  rust-atomics-<hash>/
    config.json
    source.pdf
    state.sqlite
    font.ttf
    cover-v1.png       # cache, có thể tạo lại
    book_vi.pdf        # chỉ khi hoàn tất
  reinforcement-learning-<hash>/
    ...
```

Lệnh mới trong Command Bar: `pick pdfs`, `select all books`, `clear books`, `select book <key>`, `unselect book <key>`, `start selected`, `copy selected`, `retry covers`. Để truy cập bằng bàn phím, dùng Ctrl+K rồi nhập lệnh. Các chức năng của v0.6.1 được giữ lại. Kiểm thử mới: `cargo test -p translator-desktop catalog::tests`. Các test Rust đã được viết nhưng chưa chạy trong môi trường đóng gói do không có Cargo/PDFium native.

## Giao diện Professional (v0.6.2)

- Sidebar 6 màn hình: Tổng quan, Thư viện sách, Cấu hình AI, Kết nối MCP, Giao diện, Trợ giúp. Thiết kế dựa trên quy trình công khai UI/UX Pro Max; CLI upstream không chạy được trong môi trường đóng gói.
- `DESIGN.md`: đặc tả UI/UX và ma trận WCAG 2.2 AA áp dụng cho desktop; `design-tokens.json`: token schema v1 tương thích runtime; `designs/desktop-ui-tokens.json`: token chuyên biệt cho UI native. Xem `designs/CONTRAST-REPORT.md` để biết kết quả tính tương phản; `designs/preview.html` là bản xem trước tĩnh có số liệu minh họa.
- Mặc định dùng Translator Professional nếu chưa có `appearance.json`. Nếu nâng cấp và muốn dùng giao diện mới, chọn Giao diện → Translator Professional, hoặc nhập `theme Translator Professional` trong ô lệnh. Theme cũ vẫn còn.
- Alt+1…6 chuyển màn hình, F1 trợ giúp, F5 làm mới, Tab/Shift+Tab chuyển trường có thể focus, Ctrl+K đưa focus vào ô lệnh. Nhập `help` rồi Enter để xem lệnh. Không nhập API key hoặc token vào ô lệnh; không thực thi lệnh shell.
- Model/URL/giới hạn khối và key được hiển thị theo AI provider. API key chỉ đọc từ biến môi trường. Mở MCP/Tunnel chỉ khi cần Workspace. Định dạng SQLite và pipeline dịch được giữ nguyên. v0.6.2 bổ sung source_name tùy chọn trong config.json cho sách mới.
- Đã kiểm tra schema và các cặp màu token. Chưa kiểm thử UI native/AT, focus, scale 200% hoặc biên dịch; không tuyên bố đạt toàn bộ WCAG AA. Xem checklist trong DESIGN.md.

## 0. Rust Iced Design Framework (v0.6.2)

Framework được tách thành crate `crates/iced-design-framework`, chứa design tokens, registry, widget helpers, layout schema và preset. Có thể dùng crate này từ ứng dụng Iced 0.13 khác. Ví dụ widget `components::action`, `components::panel`, `components::input`. Trong trang Giao diện, theme tùy chỉnh có thanh chỉnh bán kính card và spacing; nút Đảo thứ tự / Khôi phục mặc định đổi thứ tự các panel. Muốn đặt thứ tự bất kỳ, sao chép `designs/dashboard-layout.example.json` thành `dashboard-layout.json` ở thư mục gốc, sửa thứ tự bốn mục và khởi động lại. Không phải trình thiết kế kéo thả tổng quát.

## 0A. Chạy AI trực tiếp (không cần MCP)

1. Build `cargo build --workspace`, mở `cargo run -p translator-desktop`.
2. Đăng ký sách trong Thư viện sách hoặc mở checkpoint cũ. Dừng MCP và tunnel trước khi chạy direct translation.
3. Mở Cấu hình AI, chọn Ollama / OpenAI / Gemini / Claude, nhập model ID thực tế có quyền truy cập. Với Ollama nhập base URL, mặc định `http://127.0.0.1:11434`. Chọn model đã tải bằng `ollama list`.
4. Với API cloud, đặt biến môi trường trước khi mở GUI. Không nhập key vào model hay URL. Git Bash: `read -rs -p 'API key: ' OPENAI_API_KEY; export OPENAI_API_KEY` (thay tên biến theo bảng). PowerShell: `$env:OPENAI_API_KEY = [System.Net.NetworkCredential]::new('', (Read-Host 'API key' -AsSecureString)).Password`.
5. Giới hạn khối mặc định 5; để trống để chạy hết sách. Bấm Bắt đầu dịch; Dừng dịch dừng tiến trình, bản dịch đã commit vẫn giữ nguyên. Bấm Bắt đầu dịch lại để tiếp tục. Lưu cấu hình AI lưu provider, model, URL và giới hạn; không lưu key. Theo dõi `logs/translation.log`. Khi không còn khối, backend tự xuất `book_vi.pdf`.

| Provider | Biến môi trường | Model ID |
|---|---|---|
| Workspace / MCP | Không cần API key | ChatGPT chọn trong Workspace |
| Ollama | Không cần | Tên chính xác từ `ollama list` |
| OpenAI | OPENAI_API_KEY | Model hỗ trợ Chat Completions |
| Gemini | GEMINI_API_KEY | Model ID hỗ trợ generateContent, không có tiền tố models/ |
| Claude | ANTHROPIC_API_KEY | Model ID hỗ trợ Messages API |

CLI (ví dụ model đã cài trong Ollama):

```bash
cargo run -p ai-book-translator -- --work work/book translate --engine ollama --model qwen2.5:7b --max-chunks 5
```

Bỏ `--max-chunks` để chạy hết. Thay `--engine openai`, `gemini` hoặc `claude` và `--model` bằng ID hợp lệ. API tính phí riêng; không tự chuyển provider, không bảo đảm hạn mức chi phí. Retry tối đa 4 lần cho HTTP 429/5xx, tôn trọng Retry-After dạng số giây; lỗi khác dừng để kiểm tra. Không lưu phản hồi bị cắt. Không chạy hai worker hoặc MCP trên cùng checkpoint từ các terminal khác nhau; chưa có lease liên tiến trình. Dừng có thể vẫn phát sinh phí request đang xử lý. Cloud API nhận văn bản và glossary, hãy chỉ gửi tài liệu được phép. Không bảo đảm dịch đúng hoặc giữ code tuyệt đối: parser cũ trích xuất text theo dòng, chưa nhận diện code đầy đủ. PDF giữ xen kẽ trang gốc và bản dịch.

Tài liệu API: https://platform.openai.com/docs/api-reference/chat ; https://ai.google.dev/api/generate-content ; https://docs.anthropic.com/en/api/messages ; https://docs.ollama.com/api/chat .

### Sử dụng ngay

1. Mở GUI bằng `cargo run -p translator-desktop` sau khi build toàn bộ workspace.
2. Chọn **Giao diện** trên thanh điều hướng.
3. Nhấn **Import theme**, mở `designs/runtime-example.json` hoặc `designs/runtime-example.md`.
4. Theme Midnight Blue sẽ được kiểm tra, lưu vào registry và áp dụng ngay nếu hợp lệ. Hai file mẫu có cùng tên; chỉ import một trong hai, hoặc đổi trường `name` trước khi import bản còn lại.
5. Chuyển qua lại bằng danh sách theme trong trang Giao diện. **Xuất JSON** xuất theme tùy chỉnh đang chọn; **Xóa theme** xóa theme tùy chỉnh khỏi registry và quay về Translator Professional. Năm preset không thể xóa.

Không cần restart, build lại, API hoặc gọi MCP để đổi theme. Các tác vụ dịch, tunnel, OAuth và SQLite tiếp tục dùng Application State hiện tại. Preview trong trang Giao diện dùng dữ liệu mẫu, không phản ánh trạng thái MCP thật.

### Định dạng import

Theme thực thi dùng JSON schema version 1. Xem `designs/runtime-example.json` và `designs/runtime-theme.schema.json`. Nếu dùng Markdown, đặt cùng JSON vào đúng một khối fenced code `design-tokens` (hoặc `json design-tokens`), như `designs/runtime-example.md`. Văn bản Markdown bên ngoài khối token chỉ là mô tả. Không tự diễn giải tài liệu thiết kế tự do, CSS, JavaScript hoặc chỉ dẫn trong Markdown. Bốn DESIGN.md gốc vẫn được lưu trong `designs/` làm tài liệu tham khảo; chúng đã được thể hiện bằng preset có sẵn, không phải file import runtime chuẩn hóa.

| Token | Quy tắc |
|---|---|
| schema_version | 1 |
| name | 1–32 byte UTF-8, không trùng tên preset hoặc registry |
| background, surface, ink, primary, success, danger, border, input, button_ink | #RRGGBB |
| card_radius, input_radius | 0–64 px |
| button_radius | 0–999 px |
| border_width | 1–5 px |
| gap | 4–48 px |
| heading_size | 24–64 px |
| shadow | true hoặc false |
| headline_font, body_font, mono_font | system, archivo_black, work_sans, space_mono, poppins, nunito, plus_jakarta_sans, dm_sans, fira_code, monospace |

Validator từ chối thuộc tính lạ, dữ liệu sai kiểu, màu sai định dạng, token ngoài giới hạn, tên trùng và độ tương phản dưới 4.5:1 của chữ trên nền/surface/input và chữ trên nút chính. Giới hạn file 128 KiB, tối đa 32 theme tùy chỉnh. Không tải font hay tài nguyên từ Internet. Font cần cài trên máy. Một số widget (menu/slider) dùng palette Iced mặc định. Có trình chỉnh radius và gap cơ bản cho custom theme; với token khác, sửa file JSON rồi import với tên mới. Không tái tạo layout độc lập, animation hoặc CSS phức tạp từ tài liệu thiết kế.

### Lưu cấu hình và phục hồi

- `theme-registry.json`: registry của theme tùy chỉnh theo schema JSON.
- `appearance.json`: theme đã chọn, tương thích tên preset từ v0.5.5. Theme custom được lưu dưới dạng enum Rust đã kiểm tra.
- `desktop-settings.json`: cấu hình nghiệp vụ, không thay đổi.

Nếu muốn reset giao diện, đóng ứng dụng và đổi tên `appearance.json` thành `appearance.backup.json`. Nếu registry bị hỏng, sao lưu rồi sửa JSON hoặc đổi tên `theme-registry.json`; không ghi đè registry lỗi qua GUI. Chỉ chạy một instance desktop để tránh ghi đè cấu hình đồng thời.

### Kiểm thử

```bash
cargo test -p iced-design-framework runtime_design::tests
cargo test -p iced-design-framework design::tests
cargo test -p iced-design-framework professional::tests
```

Test thủ công: import file mẫu, chuyển preset khi MCP đang chạy, kiểm tra PID/URL/checkpoint giữ nguyên, đóng và mở lại GUI, thử import màu sai/tên trùng, export rồi import lại với tên khác. Các test Rust đã viết nhưng chưa chạy trong môi trường đóng gói do không có Cargo.

## 1. Nâng cấp từ v0.6.0 hoặc phiên bản cũ

Dừng Agent, MCP và tunnel cũ. Sao lưu `work/` (đặc biệt `state.sqlite`, `config.json`, `source.pdf`, `font.ttf`), sau đó giải nén ZIP mới và chép đè các file mã nguồn. Không xóa `work/`. Định dạng checkpoint và các module backend không thay đổi; chưa chạy kiểm thử migration thực tế. Nếu giải nén vào thư mục khác, chép thư mục `work/` hoặc chọn lại đường dẫn trong GUI. Cấu hình lưu trong `desktop-settings.json`; nếu di chuyển project, kiểm tra lại các đường dẫn tuyệt đối.

```bash
cargo check --workspace
cargo build --workspace
cargo test --workspace
cargo run -p translator-desktop
```

Phải build cả workspace vì Iced gọi executable backend cùng chế độ debug/release. Nếu dùng release: `cargo build --workspace --release` rồi `cargo run -p translator-desktop --release`.

## 2. Cài đặt Windows / Ubuntu

Windows: cài Rust qua https://rustup.rs/ (MSVC Build Tools khi được yêu cầu), VS Code, Git Bash. Trong PowerShell cài tunnel provider muốn dùng:

```powershell
winget install --id Ngrok.Ngrok
winget install --id Cloudflare.cloudflared
```

Mở lại VS Code để cập nhật PATH. Kiểm tra trong Git Bash:

```bash
rustc --version
cargo --version
ngrok version
cloudflared --version
```

Ubuntu: cài Rust, `build-essential pkg-config libxkbcommon-dev libwayland-dev libx11-dev fonts-dejavu-core`. Cài ngrok hoặc cloudflared từ hướng dẫn chính thức. Ubuntu Server headless chạy CLI backend; GUI và Tunnel Manager cần môi trường đồ họa.

Fonts giao diện: Archivo Black, Work Sans, Space Mono (cài trong hệ điều hành). PDF: `C:/Windows/Fonts/arial.ttf` hoặc `/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf`. Không cần Python.

## 3. Kiểm tra local trước khi mở Internet

Chạy trong Git Bash tại thư mục gốc:

```bash
export BOOK_AUTH_MODE=local
cargo run -p ai-book-translator -- --work work/book serve --port 8765
```

Giữ terminal chạy, mở terminal khác:

```bash
curl -i http://127.0.0.1:8765/health
curl -i http://127.0.0.1:8765/mcp \
  -H 'Content-Type: application/json' \
  -H 'Accept: application/json, text/event-stream' \
  -d '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"test","version":"1"}}}'
curl -i http://127.0.0.1:8765/mcp \
  -H 'Content-Type: application/json' \
  -H 'Accept: application/json, text/event-stream' \
  -d '{"jsonrpc":"2.0","id":2,"method":"tools/list"}'
```

Health có `status: ok`, `oauth: false`. Hai POST trả JSON-RPC hợp lệ. GET /mcp trả 405 (server dùng Streamable HTTP stateless, không cần SSE GET). Khi bật OAuth, unauthenticated POST/GET /mcp trả 401, hoặc 503 nếu đang chờ public URL. Dừng CLI bằng Ctrl+C trước khi khởi động cùng port trong GUI. Không đưa chế độ local qua tunnel; GUI từ chối mở tunnel nếu chưa xác minh OAuth.

## 4. Cấu hình OAuth (bắt buộc trước khi Khởi động tunnel)

Cloudflare / ngrok chỉ vận chuyển HTTPS, không thay thế OAuth. Backend là OAuth **Resource Server**, không phải Authorization Server. Bạn cần IdP/Authorization Server HTTPS tương thích với yêu cầu MCP của ChatGPT: Authorization Code + PKCE S256, OAuth discovery, CIMD/DCR hoặc client đã đăng ký, resource indicator được đưa vào `aud`, token introspection RFC 7662, scope `books:translate`. Đăng ký chính xác redirect URI hiển thị trong trang quản lý MCP của ChatGPT. Nhà cung cấp phải trả đủ `active`, `iss`, `sub`, `aud`, `exp`, `scope` qua introspection; nếu có `nbf` thì phải hợp lệ. Một số IdP không cung cấp các claim hoặc hỗ trợ resource indicator mặc định; phải cấu hình hoặc chọn IdP khác. Không dùng OAuth đăng nhập ngrok thay cho OAuth MCP.

Các giá trị dưới đây **chỉ là ví dụ**, không phải dịch vụ OAuth đã tạo sẵn. Thay bằng thông tin thực tế của IdP. `BOOK_OAUTH_CLIENT_ID` và secret là thông tin client introspection của resource server, không phải client ID/secret ChatGPT sử dụng ở bước đăng nhập OAuth.

```bash
export BOOK_AUTH_MODE=oauth
export BOOK_OAUTH_ISSUER='https://auth.example.com'
export BOOK_OAUTH_INTROSPECTION_URL='https://auth.example.com/introspect'
export BOOK_OAUTH_CLIENT_ID='resource-server-client'
export BOOK_OAUTH_SUBJECT='owner-subject'
read -rs -p 'OAuth introspection secret: ' BOOK_OAUTH_CLIENT_SECRET
printf '\n'
export BOOK_OAUTH_CLIENT_SECRET
```

`BOOK_OAUTH_SUBJECT` là subject chính xác của tài khoản chủ sở hữu được phép truy cập tất cả sách. Không dùng email nếu IdP trả subject khác. Nếu đã biết URL ổn định, có thể đặt `export BOOK_PUBLIC_URL='https://your-dev-domain.ngrok.app/mcp'`. GUI ưu tiên cấu hình đã lưu/nhập; nếu dùng Ngrok auto discovery, để trống URL trong GUI, `unset BOOK_PUBLIC_URL`. Khi khám phá URL mới, backend trả 503 cho tất cả MCP tools cho đến lúc gắn audience HTTPS. Health/metadata không tiết lộ nội dung sách. Sau khi biết URL, cấu hình IdP cấp token có audience chính xác URL `/mcp`, rồi liên kết OAuth trong ChatGPT.

Không commit secret. GUI chỉ lưu cấu hình không bí mật, không lưu token introspection, tunnel token hoặc API key. Các biến môi trường cần được đặt trong cùng terminal trước khi `cargo run -p translator-desktop`. Khi thay đổi biến môi trường, dừng và mở lại GUI từ terminal đã cấu hình. Không gửi token hoặc log chứa thông tin nhạy cảm vào chat.

## 5. Ngrok Free — khuyến nghị, không cần mua domain

1. Đăng ký https://dashboard.ngrok.com/ và lấy authtoken tại https://dashboard.ngrok.com/get-started/your-authtoken.
2. Chạy lệnh do ngrok cung cấp (`ngrok config add-authtoken YOUR_AUTHTOKEN`) trên máy của bạn. Đây không phải OpenAI API Key. Agent lưu token trong cấu hình riêng của ngrok; ứng dụng không lưu token đó. Có thể dùng `NGROK_AUTHTOKEN` nếu agent hỗ trợ.
3. Kiểm tra `ngrok config check`, bảo đảm web interface chỉ bind `127.0.0.1:4040` mặc định. Dừng agent ngrok khác đang chiếm port 4040.
4. Cấu hình OAuth như mục 4, chạy `cargo run -p translator-desktop`.
5. Trong Kết nối MCP, chọn Ngrok ở Tunnel Manager. Để Public HTTPS URL trống để tự khám phá, hoặc nhập URL dev domain đã biết. Nhấn Lưu cấu hình, Khởi động MCP. Sau khi local OAuth challenge/pending được xác nhận, nhấn Khởi động tunnel.
6. Rust tự chạy ngrok, lấy URL từ `http://127.0.0.1:4040/api/endpoints` (fallback `/api/tunnels`), kiểm tra upstream đúng port. Với URL tự khám phá, gắn URL vào OAuth audience trong backend; URL được lưu vào settings. Cấu hình audience tương ứng trong IdP.
7. Chờ `HTTPS đã xác minh`, nhấn Sao chép HTTPS, dùng URL đó trong ChatGPT. Trạng thái này chỉ chứng minh health, OAuth challenge và metadata; chưa kiểm chứng access token thật hoặc ChatGPT gọi tool thành công.

Không cần tự mở terminal chạy `ngrok http 8765` khi dùng GUI. Bản Rust quản lý tiến trình ngrok CLI, chạy với `--inspect=false` để giảm lưu nội dung request, và chỉ copy URL công khai sau khi probe thành công. Nếu Ngrok đã có public URL cố định thì ứng dụng dùng `--url` để tái kết nối cùng địa chỉ. Ngrok Free có hạn mức dịch vụ riêng; kiểm tra dashboard ngrok.

## 6. Cloudflare Named Tunnel

Dùng tunnel `MCP Books` đã tạo nếu bạn có domain do mình quản lý. Trong Cloudflare Zero Trust, vào Tunnels > tunnel > Published application routes (không phải private CIDR/Hostname route). Cấu hình hostname ví dụ `mcp-books.example.com`, Path trống, HTTP service `127.0.0.1:8765`.

Lấy tunnel token (không phải tunnel UUID), đặt vào terminal:

```bash
read -rs -p 'Cloudflare tunnel token: ' TUNNEL_TOKEN
printf '\n'
export TUNNEL_TOKEN
```

Cấu hình OAuth và nhập `https://mcp-books.example.com/mcp` vào GUI. Chọn CLOUDFLARE NAMED, khởi động MCP rồi Khởi động tunnel. Rust chạy `cloudflared tunnel run` với token từ biến môi trường, kiểm tra URL đã nhập. Không tự mua domain, tạo DNS hoặc Named Tunnel mới. Nếu đã cài dịch vụ cloudflared Windows, dừng connector cũ hoặc quản lý riêng để tránh chạy trùng.

## 7. Cloudflare Quick Tunnel — chỉ thử nghiệm

Không cần domain/token. Cài cloudflared, cấu hình OAuth mục 4, chọn `CLOUDFLARE QUICK (TEST)` trước khi Khởi động MCP. Public URL do cloudflared cấp, Rust đọc log và tự gắn audience. Sau khi phát hiện URL, cần cấu hình lại IdP cho URL đó. Quick Tunnel không hỗ trợ SSE, URL thay đổi khi tạo mới và không đảm bảo uptime. Không khuyến nghị cho sách riêng tư hoặc tác vụ dài. Dùng sách mẫu và kiểm thử xác thực trước.

Nếu log báo `quick tunnel provisioning failed with status 429: [10000] Tunnelstore request failed`, GUI phát hiện rate limit và có thể retry trước khi cấp URL. Sau khi URL đã gắn với OAuth, nếu tunnel lỗi/dừng, ứng dụng không tự thay URL: dừng MCP, chạy lại và cập nhật audience/Plugin. Nếu lỗi 429 kéo dài, chuyển sang Ngrok (mục 8). Không cần đăng ký domain để thử Ngrok hoặc Quick Tunnel.

## 8. Retry, chuyển provider và lưu cấu hình

- `Tự retry có giới hạn`: phát hiện HTTP 429 trong log tunnel, API ngrok và probe HTTPS; cũng xử lý tiến trình thoát / timeout xác minh 60 giây. Exponential backoff: 5, 10, 20, 40, 80 giây cho tối đa 5 lần retry trong một chuỗi lỗi. GUI kiểm tra lịch retry theo tick 3 giây, nên thời gian thực tế có thể dài hơn. Dừng retry bằng Dừng tunnel hoặc nhấn Tắt retry. Sau probe thành công, bộ đếm reset. Bản này chưa đọc Retry-After của dịch vụ.
- Không tự chuyển provider. Nhấn Dừng tunnel, Dừng MCP, chọn provider mới, kiểm tra Public URL/OAuth audience và Lưu cấu hình, khởi động lại MCP/tunnel. Việc chuyển provider có thể cần cấu hình lại IdP và MCP Plugin. Không mất dữ liệu sách.
- `desktop-settings.json`: lưu provider, URL Ngrok/Named, port, thư mục checkpoint, font, đường dẫn backend, tùy chọn retry. URL Quick không lưu vì tạm thời. Không lưu token/secret. Nút Lưu cấu hình lưu thay đổi; tự lưu khi khám phá URL. Nếu file lỗi, GUI dùng mặc định và thông báo.
- `Test local + public`: probe local `/health` + MCP initialize/challenge, public health + challenge + metadata (khi tunnel do GUI quản lý đang chạy). Không dùng access token thật trong diagnostics. Probe định kỳ khoảng 12 giây, không chạy chồng trong cùng thế hệ kết nối. Nếu mất xác nhận OAuth local, dừng tunnel.
- Nhật ký `logs/mcp.log`, `logs/tunnel.log`. Không gửi toàn bộ log nếu chứa dữ liệu nhạy cảm. Nếu GUI thoát bình thường, các tiến trình con được dừng. Nếu máy/GUI bị kill đột ngột, kiểm tra và dừng tiến trình ngrok/cloudflared/backend còn sót trước khi mở lại.

## 9. Kết nối ChatGPT

Chỉ dùng Public URL đã xác minh. ChatGPT Workspace > Plugins > Add custom MCP server (tùy quyền admin):

| Trường | Giá trị |
|---|---|
| Name | AI Book Translator |
| Connection | Server URL |
| Server URL | URL HTTPS từ Sao chép HTTPS, kết thúc `/mcp` |
| Authentication | OAuth |
| Icon | Mặc định nếu được phép |

Không chọn Connection = Tunnel (đó là OpenAI Secure MCP Tunnel), không nhập Cloudflare Tunnel ID, localhost hay ngrok web UI 4040. Thiết lập OAuth client đăng ký/redirect theo giao diện ChatGPT và IdP, thực hiện đăng nhập rồi kiểm tra `list_books`. Nếu UI yêu cầu Client ID/Secret, dùng client của ChatGPT được đăng ký với IdP, không dùng client introspection của backend. Chỉ cấp scope `books:translate`. Việc tạo Plugin phụ thuộc Workspace và khả năng tương thích OAuth thực tế.

Probe thủ công với public origin của bạn:

```bash
export MCP_ORIGIN='https://your-dev-domain.ngrok.app'
curl -i -H 'ngrok-skip-browser-warning: 1' "$MCP_ORIGIN/health"
curl -i -H 'ngrok-skip-browser-warning: 1' "$MCP_ORIGIN/.well-known/oauth-protected-resource/mcp"
curl -i -H 'ngrok-skip-browser-warning: 1' \
  -H 'Content-Type: application/json' \
  -H 'Accept: application/json, text/event-stream' \
  -d '{"jsonrpc":"2.0","id":1,"method":"tools/list"}' "$MCP_ORIGIN/mcp"
```

Kỳ vọng: 200 health với `oauth:true, oauth_pending:false`; metadata 200 với `resource` đúng URL; POST không token 401 + WWW-Authenticate, **không trả nội dung sách**. Dùng MCP Inspector để kiểm thử OAuth authorization code và gọi tool bằng token thật; không công khai tài liệu nhạy cảm nếu chưa xác nhận. Ngrok có thể hiển thị trang cảnh báo trình duyệt; diagnostics gửi header bỏ qua cảnh báo, nhưng không đảm bảo ChatGPT gửi header đó.

## 10. Đăng ký nhiều sách, dịch và xuất PDF

Trong Thư viện sách: chọn PDF nguồn, đường dẫn checkpoint mới chưa tồn tại, font TTF, backend executable. Nhấn ĐĂNG KÝ SÁCH. Không tạo thư mục cuối bằng tay. Các checkpoint cùng thư mục cha, ví dụ `work/rust-book`, `work/linux-book` — server `--work work/book serve` dùng thư viện `work/`. Chọn sách trong TỔNG QUAN để đọc tiến trình. KHÔI PHỤC dùng checkpoint hiện hữu. XUẤT PDF khi toàn bộ khối đã lưu. Không xóa `work/`.

```bash
cargo run -p ai-book-translator -- --work work/rust-book init --input book.pdf --font 'C:/Windows/Fonts/arial.ttf' --glossary glossary.example.txt
cargo run -p ai-book-translator -- --work work/rust-book status
cargo run -p ai-book-translator -- --work work/rust-book build
```

MCP Tools: `list_books`, `get_progress(book_key)`, `get_next_chunks(book_key,limit)`, `save_translation(book_key,book_id,chunk_id,translation)`, `build_pdf(book_key)`. Tạo Workspace Agent, thêm MCP plugin, sao chép `agent-instructions.md`, cấu hình lịch chạy nếu được cấp quyền. Không chạy nhiều Agent cùng một book_key (chưa task leasing); phân công mỗi Agent một sách. Một OAuth subject được truy cập mọi sách trong thư viện; chưa multi-tenant.

Chỉ xuất `work/<book_key>/book_vi.pdf` khi mọi chunk đã lưu. PDF giữ trang gốc xen kẽ trang dịch, không tái tạo hoàn toàn layout. Chưa OCR, chưa nhận diện mã nguồn mạnh hoặc kiểm chứng ngữ nghĩa tự động. MCP không tự kích hoạt lượt ChatGPT mới và không bỏ qua hạn mức Workspace.

## 11. Xử lý lỗi

| Lỗi | Kiểm tra / cách xử lý |
|---|---|
| `os error 3` | Kiểm tra thư mục gốc, backend executable và checkpoint. `cargo build --workspace`; nếu dùng Git Bash Windows: `export BOOK_TRANSLATOR_ROOT="$(pwd -W)"`. MCP server không cần sách trước khi serve. |
| `curl: (7)` | Server chưa listen. Xem `logs/mcp.log`; chạy CLI mục 3 để xác định lỗi. `netstat -ano` kiểm tra port 8765. |
| `429 / Tunnelstore` | Không liên tục tạo tunnel. Bật retry có giới hạn, nếu kéo dài chọn Ngrok. |
| `ngrok` not found | Cài agent, mở lại VS Code, kiểm tra PATH. |
| `4040 đang sử dụng` | Dừng agent cũ hoặc khôi phục cấu hình web_addr mặc định, chỉ loopback. |
| `401` khi không token | Bình thường trong OAuth mode; kiểm tra challenge/metadata. Nếu token thật vẫn 401: kiểm tra issuer, subject, audience, scope, exp và introspection. |
| `503` khi OAuth pending | Tunnel chưa cấp URL hoặc file binding chưa có URL hợp lệ. Khởi động tunnel hoặc kiểm tra log. |
| `403` | Local mode bị proxy, Origin không hợp lệ hoặc chính sách mạng. Không bỏ kiểm tra auth. |
| `502` / Cloudflare 1033 | Tunnel hoặc MCP chưa hoạt động; kiểm tra port, token, route và hostname. |
| `Plugin settings rejected` | Dùng HTTPS /mcp, kiểm tra 200 health, metadata, 401 challenge, OAuth client/redirect, quyền Workspace và MCP Inspector. |
| `HTTPS đã xác minh` nhưng ChatGPT không kết nối | Probe chưa thử token thật; kiểm tra IdP, ChatGPT transport, browser-warning và policy Workspace. |

## 12. Kiểm thử và giới hạn

`cargo test --workspace` chạy test checkpoint hiện có, kiểm tra claims OAuth, path traversal, URL normalization, parse log 429/Quick URL, exponential backoff, discovery ngrok và HTTP test OAuth pending/401/metadata. Các test được viết nhưng chưa chạy trong môi trường đóng gói do thiếu Cargo và không tải được toolchain. Cần kiểm thử tích hợp thực tế bằng tài liệu mẫu. Không đưa vào production trước khi audit bảo mật.

Tài liệu chính thức:
- https://ngrok.com/docs/gateway/agent/cli
- https://ngrok.com/docs/gateway/agent/api
- https://developers.cloudflare.com/tunnel/get-started/quick-tunnels/
- https://developers.openai.com/plugins/build/auth
- https://modelcontextprotocol.io/specification/
