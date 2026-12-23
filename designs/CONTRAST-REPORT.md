# Độ tương phản của Translator Professional

Các tỷ lệ dùng độ chói tương đối sRGB của các màu đặc trong `design-tokens.json`, `designs/desktop-ui-tokens.json` và bảng màu tối trong `professional.rs`. Màu chủ đạo mặc định là Ngọc bích.

| Thành phần | Màu chữ hoặc viền | Nền | Tỷ lệ | Ngưỡng |
|---|---|---|---:|---:|
| Văn bản trên nền | `#17272B` | `#FFFFFF` | 15.42:1 | 4.5:1 |
| Văn bản trên thẻ | `#17272B` | `#FFFFFF` | 15.42:1 | 4.5:1 |
| Ô nhập | `#17272B` | `#FFFFFF` | 15.42:1 | 4.5:1 |
| Chữ trên nút chính | `#FFFFFF` | `#0B6D60` | 6.23:1 | 4.5:1 |
| Nút chính khi trỏ | `#FFFFFF` | `#085C50` | 7.90:1 | 4.5:1 |
| Nút chính khi nhấn | `#FFFFFF` | `#074E45` | 9.61:1 | 4.5:1 |
| Gợi ý | `#59676C` | `#FFFFFF` | 5.86:1 | 4.5:1 |
| Nút phụ khi trỏ | `#17272B` | `#EFF5F3` | 13.97:1 | 4.5:1 |
| Đoạn được chọn | `#17272B` | `#B6DFD7` | 10.67:1 | 4.5:1 |
| Thành công | `#116E50` | `#ECF8EF` | 5.71:1 | 4.5:1 |
| Báo lỗi | `#A33930` | `#FDECEA` | 5.76:1 | 4.5:1 |
| Cảnh báo | `#854D0E` | `#FFF6DB` | 6.35:1 | 4.5:1 |
| Thông tin | `#17272B` | `#E4F2EE` | 13.39:1 | 4.5:1 |
| Không khả dụng | `#5C6C6D` | `#EDF1F0` | 4.83:1 | 4.5:1 |
| Viền ô nhập | `#778989` | `#FFFFFF` | 3.67:1 | 3:1 |
| Viền khi có tiêu điểm | `#0B6D60` | `#FFFFFF` | 6.23:1 | 3:1 |
| Chữ nút chính tối | `#0A302C` | `#81D8C1` | 8.51:1 | 4.5:1 |
| Văn bản tối | `#F0F4EF` | `#131B1D` | 15.71:1 | 4.5:1 |
| Văn bản trên thẻ tối | `#F0F4EF` | `#1C2527` | 14.06:1 | 4.5:1 |
| Viền ô nhập tối | `#728788` | `#1C2527` | 4.12:1 | 3:1 |

Chạy `cargo test --locked -p iced-design-framework` để kiểm tra thêm các màu chủ đạo và chế độ hiển thị. Các tỷ lệ trên chỉ áp dụng cho cặp màu đã liệt kê. Vẫn cần kiểm tra chữ trên ảnh, hiệu ứng trong suốt, điều hướng bằng bàn phím, trình đọc màn hình, tỷ lệ hiển thị 200% và các chủ đề tự nhập.
