<p align="center">
  <img src="app-icon.png" width="128" alt="aMess">
</p>

<h1 align="center">aMess</h1>

<p align="center">
  <b>Ứng dụng chat desktop gọn nhẹ, tôn trọng quyền riêng tư kèm bộ công cụ năng suất.</b><br>
  Xây dựng bằng Tauri 2 (Rust + webview hệ điều hành) cho macOS, Windows và Linux.
</p>

<p align="center">
  <a href="README.md">English</a> ·
  <a href="docs/FEATURES.md">Tính năng (Free &amp; Pro)</a> ·
  <a href="docs/ARCHITECTURE.md">Kiến trúc</a> ·
  <a href="docs/PRIVACY.md">Quyền riêng tư</a> ·
  <a href="docs/RELEASE.md">Hướng dẫn Release</a>
</p>

## Tổng quan

**aMess** bọc giao diện chat web trong một cửa sổ desktop native siêu nhẹ, bổ sung thông báo hệ điều hành, giao diện tùy biến, công cụ cửa sổ và bộ tính năng năng suất **Pro** kích hoạt ngoại tuyến.

- **100% cục bộ & riêng tư:** Không máy chủ riêng, không analytics/telemetry, không đọc hay lưu nội dung tin nhắn. Xem [docs/PRIVACY.md](docs/PRIVACY.md).
- **Bản Free:** Cửa sổ chat gọn gàng, chặn báo đang nhập, làm sạch link, thông báo native & badge chưa đọc, theme Zalo/WhatsApp/Teams, Luôn nằm trên cùng, phím tắt toàn cục ẩn/hiện, tự chạy khi khởi động, và Lịch Không làm phiền theo khung giờ + bật/tắt nhanh từ khay hệ thống.
- **Bản Pro (khóa Ed25519 ngoại tuyến):** Nhiều tài khoản tách phiên hoàn toàn, Khóa ứng dụng (PIN băm có muối + tự khóa), Chế độ riêng tư làm mờ (rê chuột/giữ `Alt` để hiện), Mẫu trả lời nhanh `/tên` (chỉ chèn, không tự gửi), Nhắc việc & ghi chú theo từng đoạn chat, Theme nâng cao (Telegram, Discord, iMessage + xuất CSS), Bảng lệnh mở rộng và Chú thích ảnh dán thẳng vào ô chat.

## Ghi công & Giấy phép

- **aMess** được phát triển bởi [Đỗ Văn An (Dva204)](https://github.com/Dva204) theo giấy phép [MIT](LICENSE).
- Fork từ dự án mã nguồn mở [fMess](https://github.com/toanbku/fmess) (giấy phép MIT, © 2026 fMess contributors).
- Sử dụng Tauri 2, Rust và các thư viện mã nguồn mở.

> **Tuyên bố miễn trừ:** aMess là dự án độc lập và **không liên kết, không được xác nhận hay tài trợ bởi Meta Platforms, Inc.**
