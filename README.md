# Portfolio cá nhân

Landing page portfolio tiếng Việt cho học sinh THPT định hướng Cơ điện tử máy tính. Dự án dùng React và Vite; hiệu ứng nền, glassmorphism và tương tác được làm bằng CSS để giữ trang nhẹ và không cần thư viện animation riêng.

## Chạy local

```sh
npm install
npm run dev
```

Tạo bản build production bằng `npm run build`.

## Tùy chỉnh nội dung

Mở `src/App.jsx` và cập nhật các hằng số ở đầu file:

- `PROFILE`: tên, vai trò, định hướng, giới thiệu, email và đường dẫn ảnh đại diện. Để `avatar` trống sẽ hiện ảnh minh họa mặc định.
- `PROJECTS`: tiêu đề, mô tả, nhãn và loại dự án. Nội dung hiện tại chỉ là placeholder.
- `SKILLS`: chủ đề hoặc kỹ năng bạn muốn giới thiệu.
- `SOCIAL_LINKS`: điền `href` cho các mạng xã hội; mục chưa có liên kết sẽ không hiển thị.

Nền aurora và các chuyển động tôn trọng cài đặt `prefers-reduced-motion` của thiết bị.
