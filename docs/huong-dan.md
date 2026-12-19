# Hướng dẫn sử dụng Rust Shot

## Cài đặt và khởi động

- Ứng dụng là một tệp `rust-shot.exe` chạy trực tiếp trên Windows 10/11, không cần cài đặt.
- Bật **Khởi động cùng Windows** trong Cài đặt → Chung nếu muốn chạy ẩn xuống khay khi đăng nhập.
- **Khi đóng cửa sổ** mặc định là Ẩn xuống khay (kể cả khi đang quay); **Thoát ứng dụng** mới hỏi dừng và lưu.
- Nhấp biểu tượng khay để hiện thanh NAV; bấm `×` để ẩn lại.

## Chụp ảnh

1. Chọn **Chụp ảnh** trên thanh công cụ.
2. Kéo chuột quanh vùng cần chụp. Mặc định ảnh được chụp ngay khi thả chuột; tắt **Chụp khi thả chuột** (Chụp ảnh → Nâng cao) để chỉnh khung rồi bấm **Chụp**.
3. Có thể chọn **Cửa sổ**, **Toàn màn hình**, **Vùng gần nhất** hoặc **Chọn màn hình** (chỉ hiện khi có từ hai màn hình).
4. Bàn phím: mũi tên di chuyển 1 px, `Space` đặt góc đầu, `Tab` chuyển thân/khung, `Enter` chốt, `Esc` hủy lớp hiện tại.
5. Ảnh hỗ trợ PNG (giữ trong suốt), JPG (nền trắng, chỉnh chất lượng) và WebP. **Bảo vệ clipboard** mặc định bật để Windows không lưu ảnh vào lịch sử clipboard hay đồng bộ đám mây.
6. Nếu tắt cả tự lưu và sao chép, thẻ **Ảnh chưa lưu** vẫn ở lại cho tới khi bạn sao chép, lưu hoặc xác nhận bỏ.

## Quay video

1. Đặt `ffmpeg.exe` cạnh `rust-shot.exe` hoặc thêm thư mục FFmpeg vào `PATH`. Với H.264, chọn bản FFmpeg có `libx264`.
2. Chọn **Quay video** và vùng cần quay. Bấm nút tròn đỏ để quay; nút tạm dừng để ngắt quãng.
3. Chế độ xuất mặc định là **Tự động**: ưu tiên ghi đồng thời khi máy có bộ mã hóa phần cứng đã kiểm tra, nếu không dùng Ghi nguồn rồi xuất. Có thể chọn thủ công Đồng thời hoặc Ghi nguồn rồi xuất trong Cấu hình xuất.
4. Mở **Cài đặt → Quay video → Cấu hình xuất…** để chọn bố cục (YouTube, TikTok, …), tối đa 3 đầu ra, kích thước, FPS, codec, chất lượng, mẫu cá nhân và xem trước.
5. Nhiều vùng: chọn nhiều nguồn (A/B/C), xuất Riêng/Gộp/Cả hai; vượt quá 3 đầu ra sẽ bị chặn và báo chọn lại.
6. **Giữ nguồn sau khi xuất** (Quay video → Nâng cao) chọn Tắt, 1/7/30 ngày hoặc Thủ công. Khi còn đầu ra lỗi chưa xử lý, bản nguồn được giữ lại để Thử lại; nút Thử lại chỉ xuất lại đầu ra lỗi.
7. Phiên đang dở được ghi manifest trong thư mục phiên; mở lại ứng dụng sẽ thấy thông báo phiên chưa hoàn tất.

## Phím tắt

- Mở **Cài đặt → Phím tắt** để gán đổi phím toàn cục, xem bộ lọc Tất cả/Đã gán/Chưa gán/Đang tắt/Xung đột/Lỗi đăng ký và danh sách phím cố định (`Esc`, `F2`, `F3`, `1`, `2`, `Enter`, mũi tên).
- Các hành động mở rộng (Thêm phiên quay, Hiện/ẩn, Thu gọn/Mở rộng NAV) chưa gán mặc định để tránh xung đột.
- `Esc` luôn đóng đúng một lớp theo thứ tự: hủy nhập phím → đóng menu → hủy hẹn giờ → đóng panel con → hủy kéo → hủy chỉnh vùng → ẩn NAV.

## Giao diện và thông báo

- Cài đặt gồm 7 trang: Chung, Chụp ảnh, Quay video, Nơi lưu, Phím tắt, Giao diện, Giới thiệu. Có tìm kiếm không dấu toàn cục, sidebar thu gọn, nhóm Nâng cao và xác nhận trước khi khôi phục mặc định.
- **Giao diện → Chuyển động** có 4 mức: Theo Windows, Đầy đủ, Giảm, Tắt. Khi Windows tắt hoạt ảnh, lựa chọn đã lưu vẫn giữ nguyên.
- Thông báo xếp hàng theo ưu tiên (dữ liệu chờ > quyết định > lỗi > cảnh báo > thành công), tạm dừng đếm khi rê chuột, thu gọn vào chuông và gộp thông báo thành công liên tiếp.
- Âm báo ứng dụng độc lập với âm thanh video. Bản này chưa hỗ trợ thu micrô/âm thanh máy tính; các điều khiển thu âm bị khóa và có giải thích.

## Tệp và dữ liệu

- Tên tệp mặc định `{prefix}-{session}-{index}.{ext}`; có thể đổi tiền tố, hậu tố, mẫu tên trong **Nơi lưu**. Trùng tên sẽ thêm `-2`, `-3`… và không ghi đè.
- **Xóa** trong lịch sử ưu tiên chuyển vào Thùng rác; nếu không thể, ứng dụng hỏi riêng **Xóa vĩnh viễn** (mặc định Hủy). **Bỏ khỏi lịch sử** chỉ ẩn mục, không xóa tệp.
- Cấu hình được ghi nguyên tử, giữ bản dự phòng `preferences.json.bak` và bảo toàn tệp hỏng. Nếu tệp thuộc phiên bản mới hơn, ứng dụng không ghi đè.

## Xử lý sự cố

- **Không bắt đầu quay được** — Kiểm tra vị trí FFmpeg và bộ mã hóa đã chọn. Thử một đầu ra MP4 với H.264 để khoanh vùng lỗi.
- **Không tìm thấy tệp** — Kiểm tra thư mục lưu của từng đầu ra, quyền ghi và dung lượng trống.
- **Video không có tiếng** — Bản này chưa hỗ trợ thu âm thanh.
- **Thanh công cụ bị ẩn** — Nhấn biểu tượng Rust Shot trong khay hệ thống để hiện lại.
- **Lỗi lưu cấu hình** — Thẻ cảnh báo có nút **Thử lại**; cấu hình hợp lệ trên đĩa và trong bộ nhớ vẫn được giữ.
