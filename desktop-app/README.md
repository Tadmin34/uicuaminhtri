# Uicuaminhtri Desktop

Ứng dụng desktop native viết bằng Rust, dùng Win32 và DWM (Desktop Window Manager). Không dùng HTML, CSS, JavaScript, React, WebView, Electron, egui hoặc framework giao diện web.

## Yêu cầu

- Windows 10/11
- Rust stable với target `x86_64-pc-windows-msvc`
- Visual Studio Build Tools 2022, workload **Desktop development with C++**
- Windows 10/11 SDK
- Windows hỗ trợ DWM backdrop cho hiệu ứng glass; trên bản Windows cũ hơn cửa sổ dùng nền màu native dự phòng

## Build và chạy

Mở PowerShell tại thư mục `desktop-app`:

```powershell
cargo fmt --check
cargo test
cargo run --release
```

Để tạo executable tối ưu:

```powershell
cargo build --release
```

### Tải bản build từ GitHub

Mỗi lần push lên nhánh `tadmin34-native-rust-desktop-app`, GitHub Actions sẽ build Windows x64 và lưu executable `uicuaminhtri-desktop-windows-x64.exe` thành artifact của workflow trong 14 ngày. Tạo tag `v*` và push tag để workflow tạo GitHub Release kèm executable:

```powershell
git tag v0.1.1
git push origin v0.1.1
```

Sau khi workflow chạy thành công, tải file từ tab **Releases** của repository.

`cargo build` trên MSVC cần linker `link.exe` và Windows SDK. Nếu máy chưa có, cài Visual Studio Build Tools từ [trang tải chính thức](https://visualstudio.microsoft.com/downloads/#build-tools-for-visual-studio-2022), chọn workload **Desktop development with C++** và Windows 10/11 SDK; sau đó chạy lệnh từ **Developer PowerShell for VS 2022** hoặc mở terminal mới.

## Tính năng

- Dock native ở cạnh dưới với phóng đại khi rê chuột và dấu chấm cho ứng dụng đã mở từ dock trong phiên hiện tại.
- Lối tắt GitHub, VS Code, Google Antigravity, Claude, GitHub Copilot và GitHub Copilot CLI.
- Nền chuyển động nhẹ được vẽ bằng Win32 khoảng 30 lần/giây; DWM backdrop cung cấp hiệu ứng kính khi được hệ điều hành hỗ trợ.
- Thả tệp `.txt` vào vùng note hoặc dock để xem tối đa 5 dòng đầu. Đọc tối đa 64 KiB, giới hạn độ dài từng dòng và thay thế chuỗi UTF-8 lỗi; BOM UTF-16 LE/BE được giải mã an toàn.

Chấm trạng thái trên dock cho biết app đã được mở từ phiên desktop hiện tại; nó không theo dõi việc người dùng đóng ứng dụng bên ngoài dock.

## Ghi công và giấy phép

Dock Windows lấy cảm hứng từ kiến trúc và trải nghiệm của [Smooth](https://github.com/fursonek/smooth) của fursonek (GPL-3.0). Không có mã nguồn của Smooth được sao chép vào ứng dụng này. Dự án được phát hành theo **GPL-3.0-only**; mã nguồn ứng dụng nằm trong thư mục này của repository và văn bản giấy phép có tại [GNU GPL v3](https://www.gnu.org/licenses/gpl-3.0.html).

Đồ họa nền chuyển động được phát triển độc lập, lấy cảm hứng từ kiến trúc nhẹ của **Sky Wallpaper**. Ghi công: [HordSky / sky-wallpaper](https://github.com/HordSky/sky-wallpaper) (MIT).
