# Hướng dẫn sử dụng Rust Shot

## Chụp ảnh

1. Chọn **Chụp ảnh** trên thanh công cụ.
2. Chọn chế độ chụp vùng, kéo chuột quanh phần cần chụp rồi thả chuột.
3. Mở lịch sử để xem ảnh vừa tạo. Nếu cần lưu tự động, kiểm tra tùy chọn lưu và thư mục ảnh trong cài đặt.

## Quay video

1. Đặt `ffmpeg.exe` cạnh `rust-shot.exe` hoặc thêm thư mục FFmpeg vào `PATH`. Với H.264, chọn bản FFmpeg có `libx264`.
2. Chọn chế độ quay video và vùng cần quay. Kiểm tra thư mục lưu video trước khi bắt đầu.
3. Nếu muốn tạo nhiều tệp từ cùng một lần quay, vào cài đặt xuất video và cấu hình tối đa ba đầu ra. Kiểm tra định dạng, kích thước và nơi lưu của từng tệp.
4. Nhấn nút tròn đỏ để quay. Dùng nút tạm dừng để ngắt quãng và nhấn lại để tiếp tục.
5. Nhấn nút vuông đỏ để dừng. Chờ lưu xong và kiểm tra từng tệp trong lịch sử.

## Xử lý sự cố

- **Không bắt đầu quay được** — Kiểm tra vị trí FFmpeg và bộ mã hóa đã chọn. Thử một đầu ra MP4 với H.264 để khoanh vùng lỗi.
- **Không tìm thấy tệp** — Kiểm tra thư mục lưu của từng đầu ra, quyền ghi và dung lượng trống. Ảnh và video có thể lưu ở hai thư mục khác nhau.
- **Video không có tiếng** — Phiên bản hiện tại chưa ghi âm thanh.
- **Thanh công cụ bị ẩn** — Nhấn biểu tượng Rust Shot trong khay hệ thống để hiện lại.
