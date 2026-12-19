# rust-shot

**Fast, lightweight screenshot and screen recording for Windows 10 and Windows 11.**

rust-shot là công cụ chụp ảnh và quay video màn hình viết bằng Rust, giao diện tiếng Việt/English, chạy hoàn toàn cục bộ và không cần cài đặt.

## Liên kết

- [Hướng dẫn sử dụng](huong-dan.md)
- [README](../README.md)
- [Tải bản beta mới nhất](https://github.com/TinhSsc/rust-shot/releases)
- [Báo lỗi / góp ý](https://github.com/TinhSsc/rust-shot/issues)

## Tính năng chính

- Chụp ảnh PNG, JPG, WebP với chất lượng chỉnh được, tự lưu và sao chép clipboard có bảo vệ.
- Quay video MP4/MKV/WebM, tạm dừng/tiếp tục, tối đa 3 đầu ra cùng lúc.
- Chế độ xuất Tự động, nhiều vùng nguồn Riêng/Gộp/Cả hai, mẫu cá nhân và xem trước.
- 7 trang cài đặt, tìm kiếm không dấu, 4 mức chuyển động, thông báo theo hàng đợi.
- Phím tắt toàn cục, khay hệ thống, tự khởi động ẩn và lưu cấu hình an toàn.

## Yêu cầu

- Windows 10/11.
- FFmpeg có `libx264` trong `PATH` hoặc đặt cạnh `rust-shot.exe` khi quay video.
