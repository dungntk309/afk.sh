# Chơi một đội trên nhiều terminal và máy

Mở `afk` trong từng terminal. Mỗi cửa sổ có menu riêng. Q đóng cửa sổ hiện tại.
Nhấn **F5** ở bất kỳ menu nào để lưu ngay. Trên Mac có thể cần **Fn + F5**.
Nếu cloud đang bật, game gửi dữ liệu chờ trước và hiển thị kết quả trong 4 giây.
Khi cửa sổ cuối đóng, daemon kiểm tra lần lưu cuối và in cảnh báo nếu chưa đồng bộ.
Nếu còn phiên của bản cũ, nhấn Q trong phiên đó trước khi mở bản mới.

## Cài đặt

Dùng cùng bản AFK.sh trên các máy. Từ repo, cài bằng `python3 -m pip install .`
trong môi trường Python 3.11 trở lên (Windows dùng `py -m pip install .`).
macOS và Linux dùng Unix socket. Windows dùng một cổng ngẫu nhiên trên
127.0.0.1 với khóa tạm riêng. Có thể kiểm tra chế độ này bằng biến
`AFK_TRANSPORT=tcp` trên macOS hoặc Linux.

## Ghép một đội thường với Supabase

Nếu đã bật cloud, không chạy lại setup hoặc init. Các bản lưu cũ được đọc trực tiếp.
Lịch sử phiên bản bắt đầu từ lần ghi đầu tiên bằng bản mới.

1. Trong `~/.config/afk-sh/supabase.env` điền SUPABASE_URL và SUPABASE_PUBLISHABLE_KEY theo dạng TÊN=giá_trị.
2. Chạy `afk cloud setup` trên máy chính. Chạy SQL in ra một lần trong Supabase SQL Editor.
3. Đóng game và chạy `afk cloud init`. Lệnh sao lưu đội local và chỉ ghi nếu cloud trống.
4. Để thêm máy, chuyển hai file supabase.env và pair.key vào cùng đường dẫn trong thư mục cá nhân trên máy mới. Chỉ cho tài khoản của bạn đọc hai file này. Ai có cả hai file có thể đọc và thay đổi đội.
5. Đóng game trên máy mới rồi chạy `afk cloud join`. Lệnh sao lưu đội cũ nếu có rồi tải đội cloud.

## Đồng bộ và xử lý sự cố

- WebSocket chỉ báo có thay đổi. Game đọc lại bản lưu qua HTTPS, kiểm tra định kỳ mỗi 30 giây hoặc mỗi 3 giây nếu WebSocket ngắt.
- Game lưu thay đổi trên máy trước khi gửi. Nếu mất mạng, giữ file `.cloud-pending` trong thư mục save. Game tự gửi lại khi đang chạy hoặc lúc mở lại. Khi đã thoát, có thể chạy `afk cloud sync`.
- `afk cloud status` hiển thị trạng thái chờ gửi và các file xung đột trước khi kiểm tra phiên bản trên máy chủ.
- Khi hai máy cùng ghi, game thử gộp thay đổi độc lập và tính lại chi phí nâng cấp. Nếu không thể gộp an toàn, cloud giữ bản đã được chấp nhận. Bản còn lại nằm trong `party-conflict-*.json`. Để chơi bản này riêng, đóng game, chạy `afk cloud off`, sau đó `afk restore ĐƯỜNG_DẪN_FILE --yes`. Join lại sẽ lấy bản cloud, không tự gộp tiến trình local riêng.
- `afk cloud history` liệt kê phiên bản hiện tại và tối đa 12 phiên bản trước. Lịch sử nằm cùng bản lưu nén và có thể ngắn hơn với đội lớn. Để quay lại một phiên bản, đóng game trên các máy và chạy `afk cloud restore REV --yes`, thay REV bằng số trong lịch sử. Game sao lưu trạng thái hiện tại, đặt lại mốc tính AFK và tạo phiên bản mới cho mọi máy.
- `afk cloud off` chuyển sang local và giữ bản cloud. Nếu còn dữ liệu chờ, cần đồng bộ trước. Hardcore và mod chỉ dùng local.
