# AI Book Translator 0.5.0 — Rust + Iced + MCP

Toàn bộ mã ứng dụng là Rust; không cần Python, pip, FastMCP, OpenAI API key hoặc Workspace Agent Access Token. ChatGPT thực hiện dịch qua MCP. RawBlock UI được giữ từ v0.4.

## Build / chạy
Cài Rust stable qua rustup, trên Windows cài Visual Studio Build Tools (C++). Ubuntu desktop: `sudo apt install build-essential pkg-config libxkbcommon-dev libwayland-dev libx11-dev libfontconfig1-dev fonts-dejavu-core`.

```sh
cargo build --workspace
cargo test -p ai-book-translator
cargo run -p translator-desktop
```

GUI mặc định tìm executable backend cùng thư mục với executable desktop. Phải build cả workspace; nếu cần chọn đường dẫn executable trong Cấu hình. Dùng TTF có glyph tiếng Việt (Arial hoặc DejaVu Sans). Chọn PDF và đường dẫn thư mục checkpoint **chưa tồn tại**, hoặc chọn checkpoint cũ rồi Khôi phục. Bấm Khởi động MCP. Không mở port ra Internet; dùng tunnel MCP được Workspace hỗ trợ. Chép Agent Instructions từ tab Hướng dẫn. Cấu hình lịch Agent nếu được cấp quyền; không có token thì ứng dụng không thể chủ động kích hoạt ChatGPT.

## CLI (headless)
```sh
cargo run -p ai-book-translator -- --work work/book init --input book.pdf --font /usr/share/fonts/truetype/dejavu/DejaVuSans.ttf --glossary glossary.example.txt
cargo run -p ai-book-translator -- --work work/book status
cargo run -p ai-book-translator -- --work work/book serve --port 8765
cargo run -p ai-book-translator -- --work work/book build
```
MCP endpoint `http://127.0.0.1:8765/mcp`, stateless JSON Streamable HTTP POST. Chỉ bind loopback, chưa có OAuth. Kiểm thử thủ công:
```sh
curl -X POST http://127.0.0.1:8765/mcp -H 'Content-Type: application/json' -H 'Accept: application/json, text/event-stream' -d '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"test","version":"1"}}}'
curl -X POST http://127.0.0.1:8765/mcp -H 'Content-Type: application/json' -d '{"jsonrpc":"2.0","id":2,"method":"tools/list"}'
```

## Giới hạn / migration
- Schema SQLite và config giữ tương thích dự kiến với 0.3/0.4. Sao lưu checkpoint trước khi thử; chưa kiểm thử migration thực tế. Không đăng ký lại vào thư mục cũ.
- lopdf trích xuất text theo thứ tự nội dung PDF, có thể sai thứ tự cột hoặc ký tự. Trang không có text bị từ chối (kể cả trang trắng); OCR chưa triển khai. Nhận diện code tự động từ font monospace chưa được thay thế; code cũ đã đánh dấu vẫn được bảo vệ, sách mới cần Agent giữ code và kiểm tra thủ công.
- PDF ghép trang gốc với trang dịch, nhúng TTF bằng CID font và ToUnicode, không khôi phục layout gốc. Chưa tạo bookmark dịch mới; giữ cây trang gốc. Dàn trang đơn giản theo độ rộng glyph, có thể ngắt giữa từ; không hỗ trợ shaping phức tạp. Nếu thiếu glyph, xuất PDF báo lỗi. Font cần có quyền nhúng.
- MCP tự triển khai bằng Axum, chưa xác nhận interoperability với ChatGPT. GET/DELETE không được hỗ trợ (HTTP 405); không dùng SSE hoặc session. Chỉ có 4 tools cũ. Không có OAuth, chỉ dùng tunnel đáng tin cậy.
- Không có Cargo trong môi trường tạo ZIP; chưa chạy cargo check/test hoặc kiểm tra PDF đầu ra. Đây là mã nguồn thử nghiệm, không phải binary đã xác nhận chạy.

## v0.5.1 - Windows path fix

Build both packages from the extracted project root: `cargo build --workspace`.
Run `cargo run -p translator-desktop` and select the backend executable in Settings if needed.
The desktop now detects the project root at runtime, resolves relative paths consistently,
and reports the executable or working directory that failed. If BOOK_TRANSLATOR_ROOT
is set, ensure it points to an existing directory. Rust compilation has not been verified.

## v0.5.2 — Independent MCP

Build: `cargo build --workspace`, then `cargo run -p translator-desktop`.
Start MCP before registering a book. The server opens the selected checkpoint on each tool call, not on startup. The checkpoint directory is intentionally not created by the server: init requires a new directory. Logs: `logs/mcp.log`.
Use COPY MCP URL for the local tunnel origin (not a public ChatGPT URL). TEST CONNECTION checks local /health. For CLI: `cargo run -p ai-book-translator -- --work work/book serve --port 8765`. Test: `curl http://127.0.0.1:8765/health`.
While the server is running, the source and font can be chosen and a book registered at the configured workspace; stop the server before switching workspaces. Existing checkpoints remain compatible.
No authentication is implemented; do not expose private book data or write tools via a public unauthenticated tunnel. ChatGPT integration and scheduled runs depend on workspace permissions.
Rust compilation and actual ChatGPT connection have not been verified in the packaging environment.
