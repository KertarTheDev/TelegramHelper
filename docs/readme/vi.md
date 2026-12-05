# TelegramHelper

[English](../../README.md) · [Ngôn ngữ khác](../../README.md#languages)

TelegramHelper là bot Telegram viết bằng Rust, có thể chạy trên máy chủ của bạn. Bot giúp chủ sở hữu tra cứu thông tin, nhận diện vật thể trong ảnh, chuyển tin nhắn thoại thành ghi chú và lên lịch lời nhắc sau khi xác nhận.

## Các tính năng

- **Cuộc trò chuyện riêng của chủ sở hữu.** Hãy đặt câu hỏi hoặc gửi ảnh hay tin nhắn thoại. Khi cần thông tin mới, bot có thể tìm trên web và trích dẫn nguồn. Bot sẽ xin xác nhận trước khi lên lịch lời nhắc.
- **Thảo luận công khai.** Bot soạn câu trả lời ngắn bằng tiếng Nga hoặc tiếng Anh cho nhóm thảo luận liên kết với kênh. Chủ sở hữu phải duyệt từng câu trả lời trước khi đăng. Thông báo kiểm duyệt được gửi riêng cho chủ sở hữu.

## Bắt đầu

Sao chép kho mã về máy chủ Linux chạy liên tục và có Docker Compose. Làm theo hướng dẫn để đăng ký bot trong BotFather, tạo khóa dự án OpenAI API và cấu hình cả hai thông tin xác thực. Lưu chúng bên ngoài kho Git.

```bash
git clone https://github.com/KertarTheDev/TelegramHelper.git
cd TelegramHelper
```

Hãy gửi `/help` trong cuộc trò chuyện riêng để kiểm tra bot có trả lời không. Bạn có thể bật thảo luận công khai sau. Bot nhận cập nhật Telegram bằng long polling, nên không cần mở cổng cho kết nối đến.

[Hướng dẫn thiết lập bằng tiếng Anh](../setup.md) · [Tài liệu dự án](../README.md)
