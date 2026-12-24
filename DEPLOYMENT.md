# AI Book Translator v0.9.5 — Deployment & Performance

**Development candidate, not production-ready.** Mã nguồn Rust/Iced được mở rộng từ v0.9.0. Cargo.lock đã commit; CI trên PR #5 ở revision c5caef7 đã xác nhận build/test/audit và native PDF/OCR trên Windows/Linux. Chưa nghiệm thu đóng gói và installer mới, chữ ký số hoặc UAT desktop thực tế. Không phát hành công khai trước khi qua các quality gate. Xem `security/DEPLOYMENT-REPORT.md`.

## 1. Nâng cấp an toàn

1. Tắt GUI, MCP, tunnel, scheduler và worker CLI; nếu có service thì dừng service.
2. Sao lưu toàn bộ `work/` trên ổ đĩa riêng (bao gồm `scheduler.sqlite`, các DB và sidecar khi còn tồn tại). Giữ nguyên bản cũ. Các file cấu hình GUI là dữ liệu cá nhân, không đưa lên Git.
3. Giải nén bản mới vào thư mục riêng. Chỉ sao chép dữ liệu và native binary đã kiểm tra checksum; không chép đè binary cũ.
4. Cài Rust stable + rustfmt + clippy. Windows cần Visual Studio C++ Build Tools/MSVC và Windows SDK. Linux GUI cần các gói phát triển X11/Wayland, fontconfig, xkbcommon, DBus và GTK. Linux headless chỉ cần toolchain C/C++, pkg-config và dependency của backend, không bắt buộc build Iced.
5. Tạo Cargo.lock lần đầu và lưu lại sau khi review. Không chạy `generate-lockfile` mỗi lần build. Chạy `cargo fmt --all` và review diff trước khi chạy `--check`. CI vẫn yêu cầu Cargo.lock đã commit.

```powershell
cargo generate-lockfile # chỉ khi chưa có Cargo.lock
cargo fmt --all
cargo check --workspace --locked
cargo test --workspace --locked
cargo build --workspace --locked
cargo run -p translator-desktop --locked
```

Kiểm thử mới: `cargo test -p ai-book-translator --test deployment --locked`; `cargo test -p task-scheduler --locked`; `cargo test -p ai-book-translator --test scheduler_cli --locked`. Mock Ollama chỉ dùng loopback, không cần API key.

## 2. Doctor / kiểm tra môi trường

```powershell
cargo run -p ai-book-translator --locked -- doctor
```

Doctor in JSON: phiên bản, OS/architecture, CPU/RAM khả dụng, trạng thái thư mục, tải thử thư viện PDFium (không render) và chạy Tesseract `--list-langs` nếu có cấu hình. Tesseract có timeout 10 giây và output bounded. Không gọi network hay đọc API key. `library_loaded` không có nghĩa PDFium đã qua kiểm thử ABI/render. `not_configured` cho OCR là trạng thái hợp lệ nếu chỉ dùng PDF có text. Chỉ cấu hình DLL/executable đã tin cậy.

```powershell
$env:BOOK_PDFIUM_LIBRARY = 'C:/path/to/native/pdfium.dll'
$env:BOOK_OCR_EXECUTABLE = 'C:/Program Files/Tesseract-OCR/tesseract.exe'
$env:BOOK_OCR_LANG = 'eng'
cargo run -p ai-book-translator --locked -- doctor
```

PDFium phải tương thích `pdfium-render = 0.9.7` / API build 7350 (lockfile đã commit). Tải từ nguồn tin cậy, xác minh đúng CPU architecture và checksum. Tesseract cài riêng. Các biến môi trường trên chỉ áp dụng trong terminal đó và tiến trình con. Với shortcut Windows, cấu hình biến môi trường người dùng một cách có chủ ý hoặc khởi chạy executable từ terminal đã cấu hình. Không tải tự động binary từ Internet.

## 3. Windows: portable và installer

```powershell
rustup target add x86_64-pc-windows-msvc
.\scripts\build-windows.ps1 -BootstrapLock -Format
```

Bỏ `-BootstrapLock -Format` khi đã có lockfile và format. Script dừng ngay nếu check/test/build thất bại. Output dự kiến `dist/AI-Book-Translator-0.9.5-win-x64-portable.zip`. Đây là script đóng gói, file binary chưa có sẵn trong source ZIP. Portable dùng thư mục cạnh executable làm root (`portable.marker`). Cả CLI và GUI cần nằm cạnh nhau.

Nếu muốn đưa PDFium DLL vào bản đóng gói, đặt DLL tại `native/pdfium.dll`, cung cấp SHA-256 **từ nguồn phát hành đáng tin cậy** bằng `-PdfiumSha256`. Không có tham số này thì không bundle DLL. Tesseract, Ollama, tunnel không đi kèm.

Để tạo installer, cài Inno Setup 6 bản hỗ trợ `x64compatible`, chỉ định ISCC.exe tin cậy:

```powershell
.\scripts\build-windows.ps1 -Installer -InnoCompiler 'C:/Program Files (x86)/Inno Setup 6/ISCC.exe'
```

Sử dụng thư mục staging mới (di chuyển artifact/staging cũ trước khi chạy lại). Installer per-user, không cần admin, dự kiến cài vào `%LOCALAPPDATA%/Programs/AI Book Translator`. `installed.marker` hướng GUI đến `%LOCALAPPDATA%/AI Book Translator/data` (khác thư mục cài đặt). `BOOK_TRANSLATOR_ROOT` được ưu tiên nếu operator đặt; tạo thư mục root trước. Uninstall không xóa sách hoặc checkpoint. Không tự migrate dữ liệu. Sao chép `work/` vào data root khi mọi tiến trình đã dừng; nếu cấu hình cũ chứa đường dẫn tuyệt đối, chọn lại work/backend. Mở CLI với `--work` trỏ chính xác thư viện dữ liệu. PDFium tìm cả `native/` cạnh backend executable.

Script tạo SHA-256 cho artifact nhưng checksum **không phải chữ ký**. Chưa có Authenticode, SBOM native, updater, hoặc ký release. Không phân phối installer unsigned như release production. Inno Setup source chưa được biên dịch/kiểm thử.

## 4. Ubuntu server, headless

```bash
sudo apt install build-essential pkg-config libdbus-1-dev tesseract-ocr tesseract-ocr-eng
bash scripts/build-linux.sh --headless --bootstrap-lock --format
```

Bỏ bootstrap/format sau lần đầu. Gói headless không build Iced; nếu cần GUI thì bỏ `--headless` và cài thêm các development packages từ CI. Script chỉ tạo tar.gz và SHA-256 khi các bước build/test thành công. Native PDFium cài riêng; không chạy tải tự động.

Service mẫu `deploy/linux/ai-book-translator.service` dành cho **Ollama loopback, qwen2.5:3b**. Chỉnh `--model` theo model đã cài và job tương ứng; không tự tải model hay chuyển cloud. Không mở MCP ra Internet từ service này. Trước khi cài, review tất cả đường dẫn và quyền. Ví dụ trên Ubuntu/systemd có cgroup v2:

```bash
# Các lệnh quản trị phải do operator thực hiện; không tự chạy trong app.
sudo useradd --system --no-create-home --shell /usr/sbin/nologin booktranslator
sudo install -d -m 0755 /opt/ai-book-translator/native
sudo install -m 0755 target/release/ai-book-translator /opt/ai-book-translator/ai-book-translator
# Nếu sử dụng PDFium, cài libpdfium.so đã kiểm tra checksum vào native/.
sudo install -d -o booktranslator -g booktranslator -m 0700 /var/lib/ai-book-translator/work
sudo install -m 0644 deploy/linux/ai-book-translator.service /etc/systemd/system/ai-book-translator.service
sudo systemd-analyze verify /etc/systemd/system/ai-book-translator.service
sudo systemctl daemon-reload
sudo systemctl enable --now ai-book-translator.service
sudo journalctl -u ai-book-translator.service -n 50 --no-pager
```

Nếu user `booktranslator` đã tồn tại, xác minh đúng danh tính thay vì tạo lại. PDF/font đầu vào do admin cung cấp ở vị trí account service đọc được (service không đọc `/home`). Đăng ký sách và enqueue dưới đúng account, trên cùng thư mục work. Chỉ dùng loopback Ollama. Ví dụ enqueue sách đã đăng ký `rust-atomics`:

```bash
sudo -u booktranslator /opt/ai-book-translator/ai-book-translator \
  --work /var/lib/ai-book-translator/work/book jobs enqueue \
  --book rust-atomics --engine ollama --model qwen2.5:3b
```

Kiểm tra `systemctl show ... -p MemoryMax -p CPUQuotaPerSecUSec -p TasksMax`. Giới hạn mẫu: MemoryHigh 768 MiB, MemoryMax 1536 MiB, CPUQuota 150% (1.5 core), TasksMax 128; cgroup áp dụng tiến trình translator và con của nó, **không áp dụng Ollama server riêng**. IPAddressDeny/Allow cần nền tảng kernel/cgroup/BPF hỗ trợ, phải kiểm chứng. Service không phải sandbox đầy đủ cho PDF không tin cậy. Restart on-abnormal tránh tự chạy tiếp hàng đợi khi provider trả lỗi thông thường. Dừng service trước backup/restore. Không dùng chung thư viện giữa service và GUI/CLI worker khác.

## 5. Hiệu năng, CPU/RAM và AI Local

Để dùng giao diện hằng ngày, chạy `cargo build --release --workspace --locked` một lần từ thư mục dự án. Lệnh này tạo cả giao diện và backend cùng phiên bản. Những lần sau mở trực tiếp `./target/release/translator-desktop` trên Linux hoặc `.\target\release\translator-desktop.exe` trên Windows. Lưu bản nháp và đóng cửa sổ cũ trước khi đổi bản chạy. Bản dựng cục bộ chưa được ký để phân phối.

Khi chạy Cargo từ thư mục dự án, `.cargo/config.toml` tối ưu riêng các thư viện vẽ bằng CPU, xử lý ảnh và phông chữ cho bản phát triển. Lần biên dịch đầu có thể lâu hơn. Mã ứng dụng vẫn giữ cấu hình gỡ lỗi. Không cần bật GPU để dùng các thay đổi này.

### Kiểm tra và giới hạn của thay đổi giao diện

Thư viện dùng chung kết quả lọc cho số lượng, phân trang và thẻ sách. Thứ tự xếp hàng vẫn theo danh mục gốc. Lần quét đầu hiển thị trạng thái chờ gọn nhẹ. Các lần quét nền vẫn giữ nội dung hiện tại. Tiến độ và số liệu QA được đọc trong cùng một giao dịch SQLite chỉ đọc sau khi kiểm tra đường dẫn. Nếu sách cũ chưa có bảng QA, số liệu QA vẫn để trống. Không có thay đổi đối với quyền OAuth, giới hạn tác vụ, quy tắc lưu bản dịch hay cấu trúc dữ liệu.

Số liệu có thể chậm một nhịp làm mới khi có người ghi đồng thời. Tệp PDF và bìa nằm ngoài giao dịch SQLite. Ổ đĩa chậm hoặc thư viện lớn vẫn có thể làm chậm lần quét đầu. Thời gian vẽ đo ở 1280 × 850 trên Linux không bao gồm thời gian mở cửa sổ của hệ điều hành. Cần đo riêng trên Windows và màn hình có tỷ lệ hiển thị cao.

### Theo dõi tài nguyên

- Dashboard Iced lấy CPU và RAM toàn máy qua `sysinfo` 0.33.1, sample CPU hai lần trong blocking task; hiển thị dữ liệu không có khi unsupported. Monitor chỉ lấy mẫu trên Tổng quan. Không lưu lịch sử telemetry hay gửi ra ngoài.
- Thư viện refresh khoảng 3s nếu đang chạy worker/MCP hoặc ở trang Jobs, 15s khi idle, F5 để cập nhật thủ công. Không spawn CLI status định kỳ mỗi 3s; tiến độ dùng scan SQLite read-only.
- `BOOK_MIN_AVAILABLE_MIB` mặc định 0 (tắt). Đặt 512 trên máy RAM thấp. Trước khi claim job, chạy khối direct CLI hoặc launch PDF worker, kiểm tra RAM khả dụng. Watch chờ 15s khi dưới ngưỡng; job đang chạy có thể pause tại ranh giới khối và cần resume thủ công. Không đo RAM riêng của cgroup, không phải hard RAM cap, không tự hủy request đang chạy, không can thiệp Ollama. Khi kiểm tra thất bại, không tiếp tục nhận việc.
- Máy RAM 4 GiB: ưu tiên thử Ollama model 1.5B–3B quantized, chỉ một job/worker, đo RAM thực tế. Ubuntu 16 GiB CPU-only: có thể thử model 3B–7B quantized; hiệu năng và chất lượng tùy model, context và phần cứng. Không tự hạ `num_ctx` hoặc `num_predict` khiến bản dịch bị cắt. Đặt `CARGO_BUILD_JOBS=2` khi máy RAM thấp cần build; không đảm bảo Iced build được với 4 GiB.

```powershell
$env:BOOK_MIN_AVAILABLE_MIB = '512'
cargo run -p translator-desktop --locked
```

## 6. Backup/restore từng cuốn sách — offline

Đóng tất cả tiến trình ghi sách, kể cả service và GUI. `--confirm-offline` là xác nhận của operator, không phải bằng chứng máy đã dừng worker. Không dùng trên thư mục đồng bộ mạng hoặc khi có chương trình khác sửa file. Giữ backup ngoài thư viện `work/` để tránh nhận dạng nhầm thành sách mới.

```powershell
New-Item -ItemType Directory -Force backups | Out-Null
cargo run -p ai-book-translator --locked -- --work work/rust-atomics backup --output backups/rust-atomics-001 --confirm-offline
cargo run -p ai-book-translator --locked -- --work work/rust-atomics-restored restore --snapshot backups/rust-atomics-001 --confirm-offline
cargo run -p ai-book-translator --locked -- --work work/rust-atomics-restored status
```

Manifest SHA-256/size cho từng file; dùng SQLite `VACUUM INTO` để snapshot dữ liệu committed bao gồm WAL, kiểm tra quick_check và identity PDF; stage tạm cùng parent, chỉ công bố sau kiểm tra. Mỗi file tối đa 1 GiB, snapshot tối đa 4 GiB, 256 files. Copy nguồn, font, config, DB, document index, cover, PDF hiện tại và archive hợp lệ. Giữ toàn bộ QA/revision trong DB. Không restore đè lên thư mục tồn tại, không copy file lạ, không chấp nhận symlink/reparse point ở file đã biết. Manifest chỉ bảo vệ phát hiện hư hỏng, không xác thực người tạo; chỉ restore backup của chính mình. Không mã hóa snapshot; nội dung sách và bản dịch vẫn riêng tư, lưu nơi ACL phù hợp.

**Không sao lưu scheduler queue hay secret store bằng lệnh per-book.** Sao lưu toàn bộ library offline nếu cần bảo toàn jobs, receipts và cấu hình; không copy `scheduler-lock.sqlite` khi đang chạy. Khi restore sách mới, enqueue job mới theo chính sách; lease cũ có thể cần hết hạn hoặc reset bằng `release-leases --confirm-all-workers-stopped` chỉ sau khi dừng hết worker. Không dùng bản sao cùng identity để chạy song song. Tính nhất quán xuyên file phụ thuộc vào việc tất cả writer thực sự đã dừng; chưa có snapshot online toàn thư viện, encryption hoặc chữ ký manifest.

## 7. Usage monitor (không phải hóa đơn)

`jobs list` và màn hình Jobs bổ sung `usage`: số response có cặp token counts hợp lệ, input/output, nhóm token bổ sung. Với Ollama dùng prompt_eval_count/eval_count; OpenAI prompt_tokens/completion_tokens; Gemini promptTokenCount/candidatesTokenCount và thoughtsTokenCount riêng; Claude input_tokens/output_tokens và cache creation/read input cộng riêng. Cập nhật trong SQLite theo số HTTP request đã precharge, idempotent khi trùng số. Chỉ lưu counts, không lưu prompt/response body hay key. Báo cáo cả response JSON hoàn chỉnh có counters trước khi validate dịch. Không tính cache hit là request mới. Nếu mất kết nối, provider không trả đủ metadata hoặc crash trước commit, số token thiếu. Dữ liệu lịch sử trước v0.9.5, direct CLI translate và MCP không được hồi tố/thống kê trong job usage. Không tự suy giá USD hoặc giới hạn chi phí USD; đối chiếu billing dashboard của provider. Ngân sách HTTP/chunk giữ nguyên.

## 8. Benchmark và release gate

```bash
cargo run -p ai-book-translator --release --locked -- benchmark-checkpoint --pages 500 --blocks-per-page 4
cargo run -p ai-book-translator --release --locked -- benchmark-checkpoint --pages 1000 --blocks-per-page 4
```

Lệnh tạo SQLite tạm với văn bản tổng hợp, đo insert, commit từng block, 50 lần đọc progress, quick_check; tối đa 10.000 blocks. Không dùng sách thật, không OCR, không AI, không benchmark toàn bộ ứng dụng. Báo cáo kiểm tra đóng gói là kết quả SQL độc lập, không phải kết quả chạy executable Rust.

Sau khi xác nhận build/test Windows/Linux, cần chạy cargo clippy, cargo audit, cargo deny, Gitleaks, native OCR/PDFium smoke tests, phục hồi checkpoint, accessibility Iced, test provider/OAuth thật, benchmark sách thực 500–1000 trang, test installer/uninstall, đánh giá supply chain và chữ ký release. Các bước này là điều kiện v1.0.0; không tự bỏ qua gate. Dùng `security/DEPLOYMENT-REPORT.md` để ghi nhận bằng chứng thực tế.

## References (API/config consulted, not certification)
- https://docs.rs/sysinfo/0.33.1/sysinfo/struct.System.html
- https://www.freedesktop.org/software/systemd/man/latest/systemd.resource-control.html
- https://jrsoftware.org/ishelp/topic_setup_privilegesrequired.htm
- https://www.sqlite.org/lang_vacuum.html

## Dependency license notice (T090)
Windows portable/installer and Linux development packaging now include `third-party-notices/` with the exact CDLA-Permissive-2.0 agreement for locked `webpki-roots 1.0.12`. This is one reviewed dependency notice, not a complete release notice inventory or license for the application. See [license review](security/LICENSE-REVIEW.md). Do not distribute publicly until owner licensing, complete notices and required release gates are resolved.

### T094 development packaging
Packagers verify the exact CA agreement before building and after staging, carry original path-vendor notices, and retain SECURITY.md in the Windows installer. The new CI builds actual Linux headless/desktop tar.gz and Windows portable ZIP/installer, checks exact file inventory, SHA-256, safe negative controls and CLI help, and attempts a silent private runner installation using only preinstalled Inno Setup. Native binaries are deliberately not bundled. No release upload/signing or full registry/native notice certification. Actual results pending. See `specs/002-dependency-remediation/runtime-uat.md`.
