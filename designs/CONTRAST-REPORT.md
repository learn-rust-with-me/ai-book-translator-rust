# Kết quả kiểm tra Design Tokens

Công thức tương phản sRGB của WCAG; kết quả tính trên màu token, không thay thế kiểm thử giao diện đã render.

| Cặp màu | Màu trước | Màu sau | Tỷ lệ | Ngưỡng | Kết quả |
|---|---|---|---:|---:|---|
| Body / canvas | `#172338` | `#F4F7FB` | 14.65:1 | 4.5:1 | Đạt |
| Body / card | `#172338` | `#FFFFFF` | 15.74:1 | 4.5:1 | Đạt |
| Body / input | `#172338` | `#FFFFFF` | 15.74:1 | 4.5:1 | Đạt |
| Primary label | `#FFFFFF` | `#1D4ED8` | 6.70:1 | 4.5:1 | Đạt |
| Primary hover | `#FFFFFF` | `#1E40AF` | 8.72:1 | 4.5:1 | Đạt |
| Primary pressed | `#FFFFFF` | `#1E3A8A` | 10.36:1 | 4.5:1 | Đạt |
| Muted / canvas | `#475569` | `#F4F7FB` | 7.05:1 | 4.5:1 | Đạt |
| Muted / card | `#475569` | `#FFFFFF` | 7.58:1 | 4.5:1 | Đạt |
| Placeholder | `#475569` | `#FFFFFF` | 7.58:1 | 4.5:1 | Đạt |
| Secondary hover | `#172338` | `#E8EEF8` | 13.51:1 | 4.5:1 | Đạt |
| Selected input text | `#172338` | `#CBDCFF` | 11.41:1 | 4.5:1 | Đạt |
| Success | `#166534` | `#ECF8EF` | 6.53:1 | 4.5:1 | Đạt |
| Danger / card | `#B42318` | `#FFFFFF` | 6.57:1 | 4.5:1 | Đạt |
| Error | `#B42318` | `#FDECEA` | 5.75:1 | 4.5:1 | Đạt |
| Danger hover | `#FFFFFF` | `#8E1C15` | 9.02:1 | 4.5:1 | Đạt |
| Warning | `#854D0E` | `#FFF6DB` | 6.35:1 | 4.5:1 | Đạt |
| Info | `#172338` | `#E8EEF8` | 13.51:1 | 4.5:1 | Đạt |
| Disabled (design target) | `#475569` | `#E8EDF4` | 6.44:1 | 4.5:1 | Đạt |
| Input border | `#748298` | `#FFFFFF` | 3.90:1 | 3:1 | Đạt |
| Border / canvas | `#748298` | `#F4F7FB` | 3.63:1 | 3:1 | Đạt |
| Focus / input | `#1D4ED8` | `#FFFFFF` | 6.70:1 | 3:1 | Đạt |
| Focus / canvas | `#1D4ED8` | `#F4F7FB` | 6.24:1 | 3:1 | Đạt |
| Primary / canvas | `#1D4ED8` | `#F4F7FB` | 6.24:1 | 3:1 | Đạt |
| Progress fill / track | `#1D4ED8` | `#E8EDF4` | 5.70:1 | 3:1 | Đạt |

- JSON runtime: hợp lệ với runtime-theme.schema.json.
- Tất cả cặp màu liệt kê đạt ngưỡng; viền trang trí không dùng để nhận diện điều khiển.
- Chưa kiểm tra UI native, NVDA/Narrator, focus khi cuộn hoặc scale 200%.
- Chưa chạy cargo check/test vì môi trường không có Rust toolchain.
