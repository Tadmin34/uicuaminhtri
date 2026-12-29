# Uicuaminhtri Desktop

Ứng dụng desktop native cho Windows, viết bằng Rust và Win32. Không có HTML, CSS, JavaScript, React, WebView hoặc Electron trong giao diện hay lõi ứng dụng.

## Build và chạy

Cần Windows 10/11, Rust stable với target `x86_64-pc-windows-msvc`, Visual Studio Build Tools 2022 (workload **Desktop development with C++**) và Windows SDK.

```powershell
cd desktop-app
cargo fmt --check
cargo test
cargo run --release
```

Tạo executable tối ưu bằng `cargo build --release`. Build local trên MSVC cần `link.exe`; nếu thiếu, cài workload C++ và Windows SDK, rồi chạy lệnh từ Developer PowerShell for Visual Studio.

## Chức năng

- Dock glass ở cạnh dưới với magnification khi rê chuột, app launcher và dấu chỉ phiên đã mở từ dock.
- Pill ghi chú nhận tệp `.txt`, chỉ đọc tối đa 64 KiB và hiển thị tối đa 5 dòng; hỗ trợ UTF-8 và BOM UTF-16 LE/BE.
- Chuyển động nền nhẹ bằng Win32; DWM backdrop được dùng khi Windows hỗ trợ.
- Lối tắt GitHub, VS Code, Google Antigravity, Claude, GitHub Copilot và Copilot CLI.
- GitHub Actions build Windows x64, lưu `.exe` làm workflow artifact và tạo GitHub Release khi push tag `v*`. Xem [hướng dẫn build và phát hành](desktop-app/README.md).

## Credits và license

Thiết kế dock lấy cảm hứng từ [Smooth](https://github.com/fursonek/smooth) của fursonek, dự án GPL-3.0. Nền động lấy cảm hứng từ [Sky Wallpaper](https://github.com/HordSky/sky-wallpaper) của HordSky, dự án MIT. Không sao chép mã nguồn từ hai dự án; các liên kết/tác giả được ghi công để minh bạch nguồn cảm hứng. Ứng dụng được cấp phép GPL-3.0-only và mã nguồn được cung cấp trong repository.