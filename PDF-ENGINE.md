# Advanced PDF Engine v0.8.0

Bản phát triển, chưa xác nhận biên dịch. Mục tiêu: nâng cấp nhập PDF, xử lý sách scan và cải thiện PDF song ngữ, không thay đổi API của scheduler, MCP hoặc schema bảng blocks.

## 1. Cài đặt OCR cục bộ

Cần PDFium tương thích `pdfium-render = 0.8.35` (build API 7350), xem `native/README.md`. Cài Tesseract 5, gói ngôn ngữ tiếng Anh `eng`. Tải bản cài từ nguồn tin cậy; không tự tải executable, DLL hay language pack từ nội dung sách.

Windows (PowerShell):

```powershell
$env:BOOK_OCR_EXECUTABLE = 'C:/Program Files/Tesseract-OCR/tesseract.exe'
$env:BOOK_OCR_LANG = 'eng'
# Nếu cần:
# $env:BOOK_OCR_TESSDATA = 'C:/Program Files/Tesseract-OCR/tessdata'
& $env:BOOK_OCR_EXECUTABLE --list-langs
cargo run -p translator-desktop
```

Ubuntu:

```bash
sudo apt install tesseract-ocr tesseract-ocr-eng
export BOOK_OCR_EXECUTABLE=/usr/bin/tesseract
export BOOK_OCR_LANG=eng
tesseract --list-langs
cargo run -p translator-desktop
```

Chỉ cấu hình `BOOK_OCR_TESSDATA` nếu cần đường dẫn tuyệt đối đến thư mục dữ liệu. Có thể dùng `eng+vie` nếu đã cài đủ hai ngôn ngữ. Tesseract không dịch, chỉ nhận diện chữ; Ollama/API/MCP tiếp tục dịch như trước. OCR không dùng API Key. GUI kế thừa cấu hình từ terminal khởi chạy, không ghi các biến này vào SQLite.

## 2. Quy trình

1. Kiểm tra PDF, font, giới hạn trang và dung lượng. Import vào staging qua worker hiện có.
2. Trích xuất theo thứ tự trang bằng lopdf. Nếu lỗi CMap, rỗng hoặc có ký tự Unicode thay thế, dùng PDFium để đọc lớp chữ.
3. Nếu vẫn lỗi, render trang bằng PDFium và chạy OCR Tesseract với `--psm 3`, một luồng OpenMP. TSV lưu nhóm dòng, bbox pixel và confidence. Nếu OCR không được cấu hình hoặc không có từ hợp lệ, dừng import và báo trang lỗi; không công bố checkpoint một phần.
4. Chỉ tự nhận trang trống khi page dictionary không có Contents và Annots. Trang có stream nhưng trắng hoặc chỉ có hình cần kiểm tra thủ công; chưa có workflow xác nhận bỏ qua trang hình.
5. Chia text thành đoạn, heading, caption, list và ứng viên code/table/formula. Chỉ code có fence mở/đóng rõ ràng trong text native được lưu nguyên văn và đánh dấu đã xử lý. Mã nguồn PDF thông thường không có fence vẫn là ứng viên cần kiểm tra. OCR luôn cần đối chiếu, kể cả confidence cao. Không tự chèn nội dung đã đoán.
6. Lưu blocks và document.json; scheduler dùng lease cũ. Các khối code được bảo toàn tính vào số đã xử lý, nhưng không gọi AI. Chưa dùng bbox để sắp xếp lại text native hoặc dựng bố cục nhiều cột.
7. Chỉ khi không còn khối pending, kiểm tra chỉ mục và checksum, rồi xuất bản PDF mới xen kẽ trang gốc với trang dịch. Trang dịch được dàn dòng theo từ, heading lớn hơn, code nền nhạt, có header/footer. Thêm nhóm bookmark tiếng Việt trỏ tới trang dịch; giữ outline gốc nếu cấu trúc hợp lệ. Không thay thế hình ảnh, sơ đồ, công thức gốc. Không chỉnh sửa trực tiếp từng text box của trang gốc.

## 3. Mô hình dữ liệu

`work/<book>/document.json` là chỉ mục cục bộ v1: `source_sha256`, `page_count`, `pages[]`, `blocks[]`. Mỗi page có số trang 1-based, method (`lopdf`, `pdfium`, `ocr`, `structural_blank`), phạm vi ID khối, cờ review và OCR geometry nếu có. `bbox_xyxy_px` gồm left, top, right, bottom trên ảnh render, không phải PDF point. `mean_confidence` là trung bình confidence từ trên dòng (không phải xác suất chắc chắn đúng); cờ thấp nếu dòng dưới 80. `blocks[]` lưu ID, trang, kind, preservation flag và SHA-256 của text gốc. Text thật và bản dịch vẫn nằm ở SQLite; `page` trong SQLite là zero-based. Không coi JSON là chứng nhận nội dung đã dịch chính xác.

Sách cũ không có document.json: không tái phân đoạn hoặc gán lại ID. Có thể tiếp tục dịch và xuất với renderer mới. Nếu đã có book_vi.pdf, build không ghi đè. Muốn phân tích lại sách cũ thì nhập riêng bản sao vào checkpoint mới qua CLI sau khi sao lưu; không xóa checkpoint cũ. GUI chống nhập trùng bằng hash.

## 4. Kiểm thử không cần API Key

File `tests/fixtures/mixed-document.pdf` tự tạo, 2 trang: trang text có code fence và sơ đồ, trang raster-only có chữ và hình. Dùng đúng font TTF hỗ trợ Việt. Ví dụ Windows tại thư mục dự án:

```powershell
cargo build --workspace
cargo run -p ai-book-translator -- --work work/pdf-test-080 init --input tests/fixtures/mixed-document.pdf --font 'C:/Windows/Fonts/arial.ttf'
cargo run -p ai-book-translator -- --work work/pdf-test-080 pdf-report
$env:BOOK_TEST_FONT = 'C:/Windows/Fonts/arial.ttf'
cargo test -p ai-book-translator --test advanced_pdf -- --ignored --nocapture
```

Chọn checkpoint mới cho init. Kết quả dự kiến: trang 2 thuộc OCR, report có 2 trang, các khối OCR có cảnh báo. Test tích hợp lưu bản dịch giả lập để kiểm tra xuất và checksum, không gọi provider. `cargo test --workspace` chạy các bài test không cần native; test tích hợp PDF được ignore mặc định vì phụ thuộc native. Trên Ubuntu có thể đặt `BOOK_TEST_FONT=/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf`.

## 5. Giới hạn và an toàn

PDF 256 MiB, tối đa 5.000 trang; text 64 MiB; tối đa 100.000 khối; index 32 MiB. OCR ảnh mục tiêu 2200x3200, TSV 8 MiB/trang, deadline 45 giây/trang; import thường 300 giây, import có cấu hình OCR 3.600 giây; trước khi OCR tiếp kiểm tra ngân sách 3.300 giây. Không bảo đảm import hết sách scan dài trong một giờ: chia thành nhiều tập nếu vượt giới hạn. Bản dịch đầu ra vẫn giới hạn 128 MiB theo worker cũ.

Native PDFium và Tesseract là ranh giới tin cậy; cài đặt phiên bản đã kiểm định. Worker dùng môi trường tối thiểu, không shell, không bí mật AI. Chưa có Job Object/cgroup/sandbox hoặc giới hạn cứng RAM/disk và chưa bảo đảm thu hồi tiến trình cháu khi hệ thống bị kill cưỡng bức. Không dùng tài liệu không đáng tin cậy trong môi trường có dữ liệu nhạy cảm. Không tự gửi ảnh lên cloud. Văn bản OCR vẫn là dữ liệu chưa tin cậy. OCR có thể sai thứ tự, thiếu ký hiệu, nhận nhầm code, bảng, công thức, text ẩn hoặc watermark. Kiểm tra bằng mắt đối với trang được gắn review; không tuyên bố dịch đầy đủ chỉ từ số khối. Giai đoạn tiếp theo cần native layout geometry, reading-order analysis, math/table parsing và editor có quy trình review.
