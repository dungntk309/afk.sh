# Kế hoạch chuyển AFK.sh sang Rust

Mốc đối chiếu là cây mã đang làm việc trước khi chuyển từng phần, gồm cả thay đổi chưa commit. Giữ bản cũ làm chuẩn đến khi kiểm tra đủ. Không sửa tỉ lệ, công thức, thứ tự cập nhật, chuỗi hiển thị, dữ liệu hay định dạng save để làm test qua.

| Thứ tự | Phạm vi | Điều kiện nghiệm thu |
|---|---|---|
| 1 | Kiểm kê Python, JS, assets, entry point, test, các đường chạy offline và mobile | Chạy bộ test hiện tại, dùng thư mục save tạm và seed cố định |
| 2 | Lõi Rust độc lập, RNG tương thích CPython, arena và tactics | So từng Frame, casts, HP, mana, thời điểm, thứ tự tick, thắng thua, lý do, cảnh báo và tổng hợp. Đủ campaign, elite, boss, tower, daily, mod, ô trống, nhiều mức difficulty |
| 3 | Cấu hình, kit, level, gear, synergy, pet, rune, talent, forge, ascend | So Unit, giá và thay đổi toàn bộ state trước/sau mỗi lệnh, gồm thiếu nguyên liệu, giới hạn và rollback |
| 4 | Engine, loot, XP, farm, progress, daily, events, endgame | RNG seed chuỗi và số, thời gian giả lập, so save sau từng bước và sau offline dài, kiểm tra ngưỡng ngày và hardcore |
| 5 | Save, migrate, backup, shared, cloud, realtime và pairing | Kiểm tra save cũ, lỗi ghi, khôi phục, lock, nhiều terminal, xung đột revision bằng bản sao và mock |
| 6 | CLI, tmux, input, UI, panel, replay, gallery | So exit code, stdout, JSON, phím tắt, kích thước terminal và giải phóng tài nguyên |
| 7 | Renderer Rust thuần thay QuickJS, art, HUD, chibi, world | So PNG với cùng đồng hồ, kiểm tra bộ nhớ, FPS và tmux |
| 8 | Mobile dùng chung core qua WASM, thay bridge và worker | So action/state, offline cache, pairing, kiểm tra trình duyệt và gói phát hành |
| 9 | Chuyển mặc định, đóng gói và loại bỏ runtime cũ | Chạy toàn bộ test trên các hệ điều hành, kiểm tra độc lập bằng subagent, đo lại trên cùng máy và dữ liệu |

Mỗi lần chuyển dùng input giống nhau cho hai bản, dừng chuyển mặc định khi khác dù chỉ một trường. Kiểm tra số thực với round ties-to-even và đúng thứ tự phép tính. Tách thời gian mô phỏng khỏi cache, chuyển đổi dữ liệu, khởi động và render. Ghi rõ số mẫu, trung vị, p95 và phiên bản build. Không dùng save thật hay gửi dữ liệu lên cloud trong benchmark.

## Trạng thái triển khai

Trên macOS và Linux, `./afk` chọn CLI Rust đã build. Hai binary `afk` và `afk-render` chạy độc lập. Rust phụ trách cả phiên chung, lưu và phục hồi, cloud, giao diện terminal, replay và vẽ PNG. JS nguồn cho hình ảnh được chuyển thành mã và dữ liệu Rust lúc phát triển. Trình duyệt vẫn dùng JS cho canvas, DOM, worker, lưu trữ và mạng, với lõi Rust qua WASM.

Giữ Python cho test đối chiếu, mod, Windows, tùy chọn QR và gói portable. Xem [bảng nghiệm thu](rust-handoff.md) và mục 21 về phạm vi đã kiểm tra. Các số đo ngày 18/12 dưới đây là mốc cũ.

## Cách kiểm tra

Chạy tại thư mục gốc. Benchmark dùng thư mục tạm. Để thử chơi không đụng tới save chính, đặt AFK_HOME trỏ tới một thư mục trống.

```sh
cargo build --release --locked --manifest-path cli/Cargo.toml
cargo build --release --locked --manifest-path core/Cargo.toml
cargo build --release --locked --manifest-path core/Cargo.toml --examples
cargo test --release --locked --manifest-path core/Cargo.toml
cargo clippy --release --locked --all-targets --manifest-path core/Cargo.toml -- -D warnings
cargo build --release --locked --manifest-path renderer/Cargo.toml
cargo test --release --locked --manifest-path renderer/Cargo.toml
AFK_CORE=python python3 -m unittest discover -s tests
AFK_CORE=rust python3 -m unittest discover -s tests
AFK_CORE=verify python3 -m unittest discover -s tests
python3 tools/bench_core.py -n 5200 --verify-only
python3 tools/bench_core.py --offline 60 3600 28800
```

Mỗi mẫu chiến đấu gồm 520 trận không dùng cache. Chạy trên cùng input, bỏ lượt làm nóng và đo 11 lần. Cột Rust thuần bỏ qua việc chuyển đổi JSON và dựng lại các đối tượng Python. Cột qua bridge gồm cả hai chi phí đó. Phép đo offline bắt đầu từ đội mới có seed 6102026 và stamp 1800000000, xóa cache trước mỗi lần chạy, đổi thứ tự hai bản sau mỗi lần và đối chiếu toàn bộ state. Không tính thời gian mở CLI, I/O của save, cloud hay vẽ hình.

## Kết quả đo độc lập ngày 18/12/2026

Máy macOS của dự án, Python 3.14.7, rustc 1.100.1, Cargo release. Mỗi ô ghi trung vị và p95 tính bằng ms. Đây là thời gian mô phỏng, không đo FPS.

| Khối lượng công việc | Python | Rust qua bridge | Rust thuần |
|---|---:|---:|---:|
| 520 trận chưa cache | 153,18 / 155,45 | 86,23 / 87,88 | 11,09 / 11,26 |
| Offline 60 giây | 3,27 / 3,47 | 2,40 / 2,46 | — |
| Offline 1 giờ | 150,68 / 156,38 | 103,84 / 107,48 | — |
| Offline 8 giờ | 1.254,45 / 1.333,11 | 842,99 / 921,26 | — |

Mô phỏng 8 giờ qua bridge giảm 32,8% thời gian trung vị. Kết quả sau mô phỏng khớp ở cả ba mốc. Lần chạy đối chiếu mở rộng gồm 5.200 trận với 342.111 khung hình không có trường nào khác theo phép so sánh của Python. Phép thử có giới hạn và không bao phủ mọi save, mod hay hệ điều hành.
