# Thiết lập Helper

[English](../setup.md) · [Ngôn ngữ khác](../../README.md#languages) · [Ubuntu v0.2.0](../upgrade-0.2.0.md)

Helper chạy bằng Docker Compose trên máy chủ Linux luôn bật. Dùng tài khoản không có quyền root nhưng truy cập được daemon Docker không ánh xạ lại UID. Cho phép HTTPS đi ra tới Telegram và OpenAI. Không cần quy tắc mạng cho kết nối đến.

## Đăng ký bot Telegram

1. Mở BotFather và gửi `/newbot`. Chọn tên hiển thị và tên người dùng còn trống, kết thúc bằng bot. Hãy bắt đầu với một bot thử nghiệm riêng. Lưu token trong trình quản lý mật khẩu, mở cuộc trò chuyện riêng với bot và gửi `/start`. [BotFather](https://t.me/BotFather) [Telegram](https://core.telegram.org/bots/tutorial)
2. Liên kết một nhóm trong cài đặt Thảo luận của kênh thử nghiệm. Dùng `/setprivacy` trong BotFather để tắt chế độ riêng tư của nhóm. Thêm bot làm thành viên thường có thể gửi tin nhắn. Nếu bot đã tham gia trước khi đổi chế độ, hãy xóa và thêm lại. Giữ chế độ khách và giao tiếp giữa các bot ở trạng thái tắt. [Telegram](https://core.telegram.org/bots/features#privacy-mode)

## Lấy khóa OpenAI

1. Chọn tổ chức API và kiểm tra ngân sách, kỳ thanh toán. Nếu dùng tín dụng từ gói đăng ký, nhận quyền lợi qua ChatGPT **Cài đặt → Thanh toán**, rồi kiểm tra số dư và ngày hết hạn trong phần thanh toán API. [OpenAI](https://help.openai.com/en/articles/20001626-api-credits-benefit-for-eligible-chatgpt-subscriptions)
2. Tạo dự án **Helper** và tài khoản dịch vụ `helper-bot` trong **Thành viên**. Lưu khóa dự án khi được hiển thị. Cho phép Responses, Moderation, Audio Transcriptions và quyền đọc mô hình cho `doctor`. Nếu có tùy chọn, bật giới hạn cứng 100 USD cho dự án. [OpenAI](https://help.openai.com/en/articles/9186755-managing-projects-in-the-api-platform)
3. Kiểm tra xem tổ chức có mua tín dụng riêng hoặc bật tự động nạp tiền hay không. Helper hạch toán chi phí ước tính của chính nó trong phần tín dụng được phân bổ.

## Cung cấp thông tin xác thực và khởi chạy riêng tư

Chạy các lệnh trong Bash từ thư mục dự án. Xuất ba thiết lập trong mỗi phiên triển khai mới. Giữ dữ liệu và thông tin xác thực ngoài ngữ cảnh dựng ảnh Docker.

```bash
export HELPER_HOME="$HOME/.config/helper"
export HELPER_UID="$(id -u)"
export HELPER_GID="$(id -g)"
(
  set -eu
  set -o noclobber
  umask 077
  install -d -m 700 "$HELPER_HOME/secrets" "$HELPER_HOME/data"
  read -rs -p 'Telegram bot token: ' helper_tg
  printf '\n'
  test -n "$helper_tg"
  printf '%s\n' "$helper_tg" > "$HELPER_HOME/secrets/telegram_bot_token"
  read -rs -p 'OpenAI project key: ' helper_oa
  printf '\n'
  test -n "$helper_oa"
  printf '%s\n' "$helper_oa" > "$HELPER_HOME/secrets/openai_api_key"
)
cp -n config.example.toml "$HELPER_HOME/config.toml"
docker compose build helper
docker compose run --rm --no-deps helper discover owner
```

Bộ chứa gắn thông tin xác thực chỉ đọc tại `/run/secrets`. Gửi mã xác minh vào cuộc trò chuyện riêng với bot rồi nhập các ID dạng số của chủ sở hữu vào cấu hình. Để gia hạn hằng tháng, đặt `period_start = 0` và `period_end = 0`. Chỉ dùng thời gian Unix cho kỳ cố định. Chọn múi giờ IANA (mặc định UTC) và giữ `public_enabled = false`. Ba khoản ngân sách tính bằng cent Mỹ, tổng cộng tối đa `budget_cents`. Giảm chúng nếu số dư thấp hơn. Dùng các trường trong cấu hình mẫu để đổi mô hình nếu cần. [Docker Compose](https://docs.docker.com/compose/how-tos/use-secrets/) [config.toml](../setup.md#budget-and-upgrade-settings)

```bash
docker compose run --rm --no-deps helper doctor
docker compose up -d helper
docker compose logs --tail=50 helper
```

Gửi câu hỏi văn bản, ảnh và tin nhắn thoại. Lên lịch lời nhắc thử, khởi động lại Helper và kiểm tra nhận tin trong chat riêng. Dùng `/remind task and date/time` để làm rõ chi tiết và `/reminders` để xem hoặc hủy lời nhắc.

## Bật chủ đề và lịch sử riêng tư

Bật chủ đề riêng tư của bot trong BotFather. Gửi câu hỏi, ảnh hoặc tin nhắn thoại trong cuộc trò chuyện chính để tự động tạo chủ đề. Dùng nút để mở chủ đề và gửi các tin nhắn tiếp theo ở đó để dùng lịch sử của chủ đề ấy. Các lệnh như `/help` trả lời trong cuộc trò chuyện hoặc chủ đề hiện tại. ID chủ sở hữu được kiểm tra ở mọi chủ đề. Khi tắt chủ đề, bot dùng cuộc trò chuyện chính. [Telegram](https://core.telegram.org/bots/features#topics-in-private-chats)

Đặt `private_history_messages = 30` trong `$HELPER_HOME/config.toml`. Giá trị hợp lệ là 0–30, trong đó 0 tắt lịch sử. Helper dùng tối đa số tin nhắn trước đó trong cùng chủ đề, gồm văn bản, bản chép lời và phản hồi có nội dung mà Telegram đã xác nhận gửi thành công. Lịch sử bắt đầu từ tin nhắn mới được xử lý và hết hạn sau bảy ngày. Lệnh, cảnh báo tự động và thông báo nhắc việc không được tính. Cuộc trò chuyện chính có lịch sử riêng. Lời nhắc đã duyệt đến chủ đề gốc, còn cảnh báo kiểm duyệt tự động đến cuộc trò chuyện chính.
Trong cuộc trò chuyện riêng của chủ sở hữu, gửi `/image <description>` để tạo một JPEG 1024×1024 chất lượng thấp. Để chỉnh sửa, gửi ảnh với chú thích `/edit <changes>` hoặc dùng lệnh đó để trả lời một ảnh trong cùng chủ đề. Bật tạo ảnh trong dự án API và cấp quyền cho các điểm cuối tạo và chỉnh sửa ảnh nếu khóa bị giới hạn. Mỗi phản hồi hiển thị chi phí OpenAI ước tính. Tin nhắn ghim trong cuộc trò chuyện riêng chính hiển thị ngân sách riêng còn lại của Helper.

Để tạo ảnh theo mẫu hoặc chỉnh sửa, ghi hướng dẫn trong chú thích hoặc gửi ảnh trước rồi nhắn hướng dẫn trong cùng chủ đề. Dùng `/image` để tạo và `/edit` để chỉnh sửa. Mở chủ đề mới để tạo từ đầu.
Dùng `/new`, các nút trong chủ đề hoặc gửi yêu cầu bằng văn bản hay giọng nói. Helper tìm thông tin hiện tại và trả lời kèm liên kết. Cấp quyền Decisions và Chat Completions cho khóa bị giới hạn. Hỏi về ảnh không chú thích trong cùng chủ đề. Âm thanh chuyển tiếp được xóa sau khi bản chép lời được gửi thành công. Lời nhắc rõ ràng được lên lịch ngay. Giới hạn mỗi yêu cầu là US$10 trong chat riêng và US$0,50 ở nơi công khai.

## Bật thảo luận công khai

1. Dừng Helper và chạy `docker compose run --rm --no-deps helper discover public`. Đăng mã xác minh vào kênh thử nghiệm. Lệnh tiêu thụ cập nhật để tìm mã, nên hãy chạy trước khi theo dõi thường xuyên và giữ thời gian ngừng ngắn.
2. Xác minh rồi nhập ID của kênh và nhóm. Đặt `public_enabled = true`, chạy lại `doctor` và khởi động dịch vụ. Kiểm tra bình luận thông thường, trả lời lồng nhau, quyền duyệt riêng của chủ sở hữu, trích dẫn và cảnh báo riêng trong nhóm thử trước khi dùng kênh thật.
3. Báo cho người tham gia biết về việc xử lý tự động. Dùng `/pause` và `/resume` để điều khiển đăng bài, `/review` để xem bản nháp và báo cáo, `/status` để xem sự cố xử lý hoặc gửi. Kiểm duyệt tiếp tục khi tạm dừng đăng bài. Chat riêng vẫn hoạt động. Phản hồi đã duyệt ở trong hàng đợi đến khi tiếp tục, trừ khi hết hạn hoặc luồng thảo luận gốc bị chỉnh sửa.

## Khôi phục và bảo trì

- Kiểm tra trong Telegram trước khi xử lý thủ công tin chưa rõ đã gửi hay chưa. Helper không tự gửi lại. Lời nhắc đang chờ vẫn còn sau khi khởi động lại. Nếu ngừng polling 24 giờ, một số cập nhật có thể không khôi phục được qua Bot API.
- Để sao lưu nhất quán, dừng bộ chứa, sao chép cơ sở dữ liệu SQLite cùng các tệp `-wal` và `-shm` tương ứng vào nơi được bảo vệ, rồi khởi động lại. Khi khôi phục, dừng dịch vụ, đặt lại đúng bộ tệp, chạy `doctor` và thử chat riêng. Xóa bản sao theo chính sách lưu giữ tại chỗ.
- Đổi thông tin xác thực bằng cách thay tệp có quyền 0600 rồi tạo lại bộ chứa với `docker compose up -d --force-recreate helper`. Thu hồi khóa OpenAI cũ sau khi kiểm tra khóa mới. BotFather có thể thay token bot đã lộ.
- Xác minh bản dựng Rust bằng `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` và `cargo test --locked`.
