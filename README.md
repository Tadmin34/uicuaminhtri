# uicuaminhtri

Landing page portfolio tiếng Việt cho học sinh THPT định hướng Cơ điện tử máy tính. Dự án web dùng React và Vite; hiệu ứng nền, glassmorphism và tương tác được làm bằng CSS để giữ trang nhẹ và không cần thư viện animation riêng.

## Portfolio web

```powershell
npm install
npm run dev
```

Tạo bản production bằng `npm run build`.

### Tùy chỉnh portfolio

Mở `src/App.jsx` và cập nhật các hằng số ở đầu file:

- `PROFILE`: tên, vai trò, định hướng, giới thiệu, email và đường dẫn ảnh đại diện. Để `avatar` trống sẽ hiện ảnh minh họa mặc định.
- `PROJECTS`: tiêu đề, mô tả, nhãn và loại dự án.
- `SKILLS`: chủ đề hoặc kỹ năng cần giới thiệu.
- `SOCIAL_LINKS`: điền `href` cho mạng xã hội; mục chưa có liên kết sẽ không hiển thị.

Nền aurora và chuyển động tôn trọng cài đặt `prefers-reduced-motion` của thiết bị.

## Ứng dụng desktop Windows

Ứng dụng native nằm trong [`desktop-app`](desktop-app/README.md). Cần Rust stable (MSVC toolchain), Visual Studio Build Tools với workload **Desktop development with C++**, và Windows 10/11 SDK.

```powershell
cd desktop-app
cargo run --release
```

## Nguồn tham khảo và giấy phép

Ứng dụng Rust được phát triển độc lập, không sao chép mã nguồn từ các dự án tham khảo. Thiết kế dock Windows tham khảo ý tưởng từ [Smooth](https://github.com/fursonek/smooth), một dự án GPL-3.0. Đồ họa nền chuyển động lấy cảm hứng từ mục tiêu tiết kiệm tài nguyên của [Sky Wallpaper](https://github.com/HordSky/sky-wallpaper); tác giả HordSky được ghi công, kèm liên kết, trong README của ứng dụng.

Mã nguồn desktop-app được phát hành theo GPL-3.0-only để giữ tương thích với yêu cầu copyleft nếu sau này tích hợp mã GPL; mã nguồn của dự án này được cung cấp trong repository. Portfolio web hiện vẫn là ứng dụng React/Vite độc lập.