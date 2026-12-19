# AFK.sh Mobile 1.0

[Chơi trực tiếp](https://dungntk309.github.io/afk.sh/play/)

Bản web dùng chung engine, dữ liệu tướng, công thức AFK và định dạng save của bản terminal. Lõi Rust (`core/`) build ra WebAssembly (`afk_core.wasm`) chạy trong Web Worker, không cần Python trong trình duyệt. Bản build từ mã nguồn hiện tại dùng thêm `afk_render.wasm` để tạo giao diện, tính thời điểm đòn đánh và vẽ nhân vật, hiệu ứng, nền, HUD. JavaScript nối WASM với trình duyệt, xử lý điều hướng, sự kiện, lưu trữ, mạng và cache offline.

## Chạy trên máy phát triển

Để build bằng Rust, chạy từ thư mục gốc và chọn một thư mục đầu ra mới.

```sh
rustup target add wasm32-unknown-unknown
cargo run --locked --release --manifest-path cli/Cargo.toml --example build_web -- dist/web
```

Dùng HTTP trên localhost hoặc HTTPS để mở thư mục đã build. Quy trình tạo ZIP và kiểm thử trình duyệt hiện có dùng thêm Python 3.11+ và Node.js 20+.

```sh
npm --prefix mobile ci
npm --prefix mobile start
```

Mở [bản cục bộ](http://127.0.0.1:8759/) trên chính máy đang chạy lệnh. Nếu cổng 8759 đang chạy sẵn thì chỉ cần mở trang. Để build riêng, chạy `npm --prefix mobile run build`. Kết quả nằm ở `docs/play/` và `dist/afk-mobile-1.0.zip`. GitHub Pages phục vụ bản phát hành trong docs/play. Khi cổng 8759 đã chạy đúng game, lệnh start sẽ in lại URL. Nếu cổng đó là ứng dụng khác, dùng địa chỉ mới mà lệnh in ra.

## Cảnh chiến đấu và quái

Trong màn hình chiến đấu, **Cảnh theo ải** tự đổi môi trường sau mỗi 10 ải. Chọn tên bất kỳ để xem thử trong trận hiện tại. Thay cảnh chỉ đổi hình ảnh. Chọn lại **Cảnh theo ải** để trở về mặc định.

**Quái chibi** giữ loài quái của ải. **Quái theo cảnh** đổi tạo hình theo môi trường đang xem. **Quái gốc** dùng sprite cũ. Tùy chọn này được lưu trên trình duyệt. Màu trang phục của đội hình được áp dụng lên tướng chibi.

[Thư viện 10 nền](battle-worlds/index.html) chạy độc lập với save. Chọn một cảnh, dừng ở khung hình mình thích và tải PNG 480 × 200. Khi cần phóng to, dùng nearest-neighbor theo bội số nguyên.

Mã vẽ nằm trong `renderer/src/`. Các công cụ xuất dữ liệu mỹ thuật dùng `mobile/src/world.js` và `mobile/src/chibi.js`. Để giữ cả hai module WASM đã build khi cập nhật HTML hoặc CSS, chạy `python3 mobile/build.py --keep-engine`. Thêm `--out <thư mục>` để build ra chỗ khác thay vì `docs/play`. Chạy `python3 mobile/serve.py` rồi dùng `node mobile/world-test.cjs` để kiểm tra cảnh trên Chrome. Ảnh kiểm tra nằm trong `output/playwright/worlds/`.

## Chơi trên điện thoại

1. Giải nén gói web lên một địa chỉ HTTPS do bạn kiểm soát. Có thể đặt dưới thư mục con như `/play/`. Phục vụ tệp .wasm với kiểu application/wasm và cho phép tải .zip, .py, .js và .webmanifest. Dùng tên miền riêng cho game khi bật cloud. Các trang cùng origin có thể đọc IndexedDB của nhau.
2. Truy cập URL có dấu / cuối. Lần đầu cần mạng để tải khoảng 15 MB trước nén. Chờ Menu hiện **Sẵn sàng chơi offline**.
3. Trên iPhone, mở Safari, chọn Chia sẻ → Thêm vào MH chính. Trên Android, mở Chrome, chọn Cài đặt ứng dụng hoặc Thêm vào màn hình chính. Mở lại bằng biểu tượng Bram trước khi ghép đội.
4. Vào Túi đồ, mở năm rương rồi chọn Mặc đồ tốt nhất. Chạm tướng để nâng cấp, vuốt ngang để đổi tướng. Chạm hai lần lên chiến trường để bật hoặc tắt chế độ ngắm trận đấu. Nút Auto điều khiển việc tự đánh boss. Đội luôn farm khi còn ải.
5. Phó bản có phòng luyện tập miễn phí ngay từ đầu. Tháp và boss ngày mở sau ải 5, thú và vòng quay sau ải 10, hầm ngục sau ải 20. Skin có thể xem thử trong Tủ đồ. Sprite chiến đấu và chân dung dùng bảng màu của skin đang mặc.

Khi tắt ứng dụng, tiến độ được tính bù lúc mở lại theo giới hạn AFK của đội. Dữ liệu nằm trong IndexedDB của trình duyệt hoặc ứng dụng đã cài. Dùng một tab cho mỗi đội. Nếu một tab khác vừa lưu, tải lại để nhận phiên bản mới. Tải bản sao JSON trong Menu → Cloud trước khi gỡ ứng dụng hoặc xóa dữ liệu trình duyệt.

## Ghép với terminal

- Chỉ dùng cho đội thường, cùng phiên bản game. Không đưa pair.key, khóa quản trị hay file .env lên web.
- Nếu chưa có cloud, làm theo [hướng dẫn Supabase](cloud-vi.md). Lệnh `afk cloud setup` trong bản này đã kèm SQL ghép điện thoại.
- Nếu dự án đã có cloud, chạy một lần nội dung [pair.sql](../afk_sh/pair.sql) trong Supabase SQL Editor. Giữ nguyên bảng save và khóa ghép máy hiện tại.
- Từ checkout này, chạy `python3 -m afk_sh cloud pair` rồi dán mã vào Menu → Cloud → Ghép đội. Mã dùng một lần trong ba phút. Tạo mã mới sẽ vô hiệu mã cũ. Bản trên mobile được sao lưu cục bộ trước khi thay bằng bản cloud.
- Để hiện QR, cài `python3 -m pip install '.[mobile]'` trong môi trường ảo, sau đó chạy `python3 -m afk_sh cloud pair --url https://dungntk309.github.io/afk.sh/play/` với URL triển khai của chính bạn. Quét QR mở trình duyệt. Nếu muốn liên kết ứng dụng đã cài, dán liên kết vào ứng dụng đó. Giữ mã và liên kết riêng tư. Ai đổi mã thành công có thể đọc và cập nhật đội sau khi mã hết hạn.
- Thiết bị đã ghép giữ thông tin kết nối trong IndexedDB. Ngắt liên kết chỉ xóa thông tin ở ứng dụng đó. Khi mất thiết bị, cần thay khóa ghép và verifier của dự án để thu hồi quyền.
- Khi đang mở, game gửi thay đổi sau thao tác, kiểm tra cloud mỗi 30 giây và định kỳ ghi tiến độ farm. Khi mất mạng, dữ liệu chờ được giữ trên máy và gửi lại khi mở ứng dụng có mạng. Chờ **Đã đồng bộ** trước khi đổi máy.
- Nếu hai máy cùng ghi, mobile tạm dừng gửi. Vào Cloud tải save cục bộ, rồi chọn Dùng bản cloud hoặc ngắt liên kết để tiếp tục chơi riêng. Có thể tải bản trước lần đổi đội gần nhất. Lịch sử cloud xem bằng `afk cloud history`.

## Kiểm thử

Chạy `python3 -m unittest discover` ở thư mục gốc. Khi máy chủ cục bộ đang chạy, mở terminal thứ hai, chạy các lệnh sau trên máy có Chrome.

```sh
cd mobile
npx playwright install webkit
npm test
```

Bộ kiểm thử mở Chrome và WebKit với viewport điện thoại, thực hiện thao tác cảm ứng, tải lại offline và chụp màn hình vào `output/playwright/`. Phần cloud chạy SQL trên PGlite tạm thời, giả lập lớp HTTP Supabase, kiểm tra dùng lại mã, đọc save bằng terminal, mất mạng, gửi lại và xử lý xung đột. Cần kiểm tra thêm trên thiết bị thật và dự án Supabase đích trước khi phát hành rộng rãi.
