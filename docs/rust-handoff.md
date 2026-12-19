# AFK.sh | Bàn giao chuyển phần còn lại sang Rust

Ngày kiểm kê 18/12/2026 · Commit nền trước migration `43dfb02` · Dùng commit chứa file này hoặc bản mới hơn.

**Cập nhật 19/12/2026** · Xem mục 24 trước khi tiếp tục. Các mục 1–23 ghi lại các mốc trước đó. Mục 2 là mốc lịch sử. Ba crate hiện tại là `core`, `cli` và `renderer`. Bản chơi độc lập trên macOS và Linux dùng hai binary Rust.

## Lệnh giao việc cho agent

> Đọc file này và [kế hoạch gốc](rust-migration.md). Kiểm tra checkout có đủ hai crate và adapter. Bắt đầu từ A0 và A1, sau đó triển khai A2 đến A4 theo thứ tự. Viết code, test đối chiếu, chạy benchmark và cập nhật bảng tiến độ ngay trong file này. Nếu được giao toàn bộ migration, tiếp tục từ B đến H. Giữ nguyên gameplay, save cũ, giao diện, nội dung tiếng Việt và hành vi offline. Khi phát hiện sai khác, lưu trường hợp tái hiện tối thiểu, sửa và chạy lại trước khi bật mặc định. Báo rõ phần nào vẫn đi qua Python hoặc JS.

**Điểm dừng cho một đợt chỉ làm engine** là A4. Nếu chưa đủ điều kiện bật mặc định, giữ đường chạy cũ, ghi rõ nhánh còn thiếu và kết quả đối chiếu. Các tên hàm và file mới bên dưới là đề xuất.

## 1. Kiểm tra checkout trước khi sửa

Chạy từ thư mục chứa `afk`, `core/`, `renderer/` và `mobile/`.

```sh
git rev-parse --short HEAD
git status --short
git diff --stat
git ls-files --others --exclude-standard -- core renderer afk_sh/native.py tools/bench_core.py tests/test_native_core.py tests/test_native_renderer.py docs/rust*.md
python3 --version
rustc --version
cargo --version
```

- Kiểm tra hai crate Rust, adapter Python, hai file test native, benchmark và tài liệu migration bằng `git ls-files core renderer afk_sh/native.py tests/test_native_*.py tools/bench_core.py docs/rust*.md`. Kiểm tra cả mã nhúng từ `afk_sh/` và `mobile/src/`. Commit nền 43dfb02 chưa có các file Rust.
- Bảo toàn thay đổi có sẵn. Tránh reset, clean, stash toàn repo hoặc đưa asset thử nghiệm, thư mục target, dữ liệu cá nhân vào commit. Ghi nhận lỗi test có sẵn trước khi sửa.
- Dùng thư mục save tạm, đồng hồ giả, seed cố định và mock mạng. Không kết nối cloud thật, sửa save thật, dừng phiên đang chơi hay publish bản build trong quá trình kiểm tra.
- Khi đọc mã, ưu tiên tìm theo tên hàm vì số dòng sẽ thay đổi. Đối chiếu lại với HEAD và working tree nếu nhận việc sau ngày trên.

## 2. Ranh giới lúc bắt đầu chuyển đổi

| Mảng | Đã có | Vẫn cần làm |
|---|---|---|
| Khởi chạy | `afk` gọi `afk_sh.cli.run`. `afk_sh/arena.py` chọn backend khi import | Python vẫn khởi chạy game. Có thư viện release trong checkout thì tự chọn Rust. Phiên cũ giữ backend cũ |
| Core | `core/src/lib.rs` xuất C ABI. `afk_sh/native.py` dùng ctypes, JSON và struct | Chuyển đổi dữ liệu, dựng lại Frame và một số fallback còn ở Python. Không mặc định mọi phép tính đều chạy Rust khi chọn rust |
| Trận đấu | `arena.rs`, `random.rs` xử lý timeline, chiến thuật và RNG | Python chuẩn bị team, kit, scale, rule, xử lý kết quả. Kiểm tra cả giới hạn số và mod |
| Tướng | `build.rs`, `skills.rs` trong `core/src/` tính chỉ số, bonus, kỹ năng và tự phân điểm | Thay đổi inventory, nâng cấp, chi phí, điều kiện và cập nhật state còn ở Python |
| Tiến trình | `farm.rs`, `progress.rs`, `drops.rs` tính dự báo, thưởng, XP, giá đột phá và drop wave thường | `engine.py` vẫn lặp từng wave, gọi các phép tính, cộng thưởng, cập nhật log và xử lý boss |
| Terminal | `cli/` (binary `afk`: lệnh, giao diện tương tác, daemon, cloud), `renderer/` (PNG, mã vẽ JS dịch sẵn sang Rust, không QuickJS) | Windows: giao diện tương tác vẫn qua Python (`ui.rs`, `tty.rs` chỉ có trên unix). Mod (`AFK_MOD`) vẫn qua Python |
| Web/mobile | `mobile/src/worker.js` nạp `afk_core.wasm` qua `core.js` (`afk_mobile` thay `bridge.py`), dùng IndexedDB | Không còn Pyodide hay engine.zip (mục 20). JS giữ DOM, worker, IndexedDB, service worker, gọi Supabase và vẽ canvas |

**Đích cuối** là CLI và renderer chạy độc lập khi máy người chơi không có Python, Node hoặc QuickJS, cùng core Rust chạy được trên web qua WASM. Phân biệt JS kết nối API trình duyệt với JS xử lý game và vẽ. Nếu còn JS cho DOM, worker hoặc lưu trữ, liệt kê cụ thể khi bàn giao. Có thể giữ Python làm chuẩn test trong giai đoạn chuyển.

## 3. Bảng công việc

Đánh dấu sau khi có bằng chứng kiểm tra. Mỗi hàng ghi thêm file thay đổi, lệnh đã chạy, số test bỏ qua và vấn đề còn lại.

| ID | Trạng thái lúc giao | Kết quả cần có |
|---|---|---|
| A0 | [x] | Mốc đối chiếu tái lập được trên checkout nhận việc · 266 test pass ở python/rust/verify, 0 skip, 5.200 trận khớp. Số đo mốc ở mục 9 |
| A1 | [x] | Bộ test trạng thái sau từng bước cho advance và sync · `tests/test_native_advance.py`: 28 kịch bản × python/rust/verify, thêm lượt ép giao lại sau 1 và 3 wave. So toàn bộ g, giá trị trả về và JSON lưu sau **từng** action; in đường dẫn trường đầu tiên lệch |
| A2 | [x] | Rust xử lý nhiều wave thường trong một lần gọi, fallback an toàn · `core/src/advance.rs`, `afk_advance`, `native.advance_waves`, `engine.reference_advance` |
| A3 | [x] | Toàn bộ vòng lặp chạy Rust, gồm trận boss thắng (đồ unique, chìa, kỷ lục, mở tính năng, huy hiệu, đá, xu) và thua (`reports.defeat`, gate), hardcore ngã ở boss, `reset` → `best_stage`. `Loop::boss`, `Loop::boss_won`, `Battle::defeat`. 8 giờ offline còn 1 lần gọi `afk_advance`. Chi tiết ở mục 12 |
| A4 | [x] | Sync offline, kiểm tra cả ba backend và số đo mới · 275 test pass ở cả ba backend. `tools/bench_core.py --offline … --sync …` đo python, rust-wave, rust và số lần qua ABI |
| B | [x] | `claim`, `upgrade`, `rune`, `fuse_keys`, `changed`, `best_stage`, `equip`, `equip_best`, `salvage`, `open_boxes` (gồm `roll`, `enrich`, `discover`), `fuse_items` (`core/src/actions.rs`, `core/src/items.rs`), `kits.learn/place/choose/reset`, `forms.pin`, `ascend.advance/toggle_omni/trade_dust` (`core/src/actions/heroes.rs`, mục 13), `forge.apply/ascend`, `runes.put_in/take_out/auto/salvage_low/enhance/run` khi quét tầng (`core/src/actions/gear.rs`, mục 14). Giữ Python có chủ đích: `talents.breakthrough` kiểu cũ. Chuyển sang C: tầng hầm ngục cần đánh (`runes.run` lần đầu), cosmetics (`events.buy`) |
| C | [x] | Xong (mục 15–17, 20; 19/12/2026): `daily.fight`, `ascend.apex`, `runes.run` lần đầu chạy Rust và trả trận cho replay (`core/src/actions/fights.rs`, `tests/test_native_fights.py`, pass cả 3 backend). `endgame.act`, `journey`, trang ghi state của `progress.act` (`play`), `tower_season` đã viết ở `core/src/actions/endgame.rs`: đã sửa 3 lỗi verify, có `tests/test_native_endgame.py`. `onboard.check/seen` chạy Rust (`core/src/actions/onboard.rs`, `tests/test_native_onboard.py`). 329/329 pass cả 3 backend. Nút xóa save (`engine.reset_save`) và `onboard.normalise` để lại cho D, `wheel.py` chỉ vẽ nên thuộc F (mục 17). Trước đó (mục 15): `events.star_up/finish_quest/spin/spins/buy/feat`, tủ đồ trong `events.act`, `daily.claim_task` (`core/src/actions/events.rs`). Các hoạt động này cũng chạy trong Rust ở bản web (mục 20): `tests/test_native_mobile.py` gọi mọi trang qua `afk_mobile` |
| D | [x] | Xong (mục 18–19, 21; 19/12/2026): `engine.new`, `migrate` với mọi `upgrade_*` và `normalise` (`core/src/actions/save.rs`), `save`, `load` kèm backup, `reset_save` (`core/src/store.rs`), JSON giống hệt `json.dumps` (`core/src/pyjson.rs`), `cloud.pack/prepare_write/unpack`. Daemon phiên chung `shared.py` (`cli/src/shared.rs`: giao thức dòng, `begin`/commit/`close`, unix socket và TCP, checkpoint, hàng đợi `.cloud-pending`), Supabase `cloud.Cloud` + outbox + `reconcile` + `afk cloud *` (`cli/src/cloud.rs`), realtime (`cli/src/realtime.rs`, chỉ làm mới cache), pairing (`afk cloud pair`). `Session` phía client giờ giữ `pending` như `shared.Session.frame` (mục 21). Test: `test_native_save`, `test_native_shared`, `test_native_cloud_cli`, test Rust `local_broadcast_only_invalidates`
| E | [x] | Xong trên Linux/macOS (mục 19, 21; 19/12/2026): binary `afk` Rust chạy mọi lệnh không cần Python, kể cả giao diện tương tác. `cli/src/ui.rs` port `ui.play` từng phím (menu, kho, đội, lò rèn, mọi trang hoạt động, replay, vòng quay, rương ngày, hộp thoại kỹ năng/tủ đồ/luyện tập, hiện thưởng, màn chào, chuột SGR, Tab, F5, J/V/Y, `--compact/--minimal/--ascii/--theme/--no-animation`), `cli/src/term/` (màn hình, `panels`, `progress`, `replay`, `studio`, `uikit`, `wheel`, `gallery`, `dots`, cảnh chiến đấu), `cli/src/tty.rs` (phím như `ui.key`, chuột, canvas HD), `cli/src/statusbar.rs` (`bar`). `afk __script` chạy client trên save trong bộ nhớ để so với Python: `tests/test_native_play.py` 13 test, mọi khung hình và save cuối khớp. Còn qua Python có chủ đích: `AFK_MOD`, `AFK_UI=python`, giao diện tương tác trên Windows
| F | [x] | Xong (19/12/2026): `renderer` không còn QuickJS. Mã vẽ JS dùng chung với bản web (canvas, scene, world, chibi, arena-art, cast, pixel-hud, bram-hd, effects) được `tools/export_art.cjs` dịch sẵn thành Rust (`renderer/src/art/generated.rs`, có `--check` trong CI); `surface.rs`, `effects.rs`, `hud.rs`, `world.rs` vẽ native. `tests/test_native_renderer.py::test_reference_frames`: 27 khung hình output QuickJS đã đóng băng (`tests/render_frames.json`) giống từng byte PNG. `tools/compare_renderer.py` so bản tham chiếu với bản release. Đã lưu thêm 536 hash tham chiếu, xem mục 22. |
| G | [x] | Xong (mục 19–20, 19/12/2026): core build ra WASM (`tools/build_wasm.py` → `mobile/src/afk_core.wasm`), lớp JS `mobile/src/core.js`. `bridge.py` chuyển sang Rust: `core/src/mobile.rs` (`run`, `candidate`, `restore`, ABI `afk_mobile`) và `core/src/actions/pages.rs` (`progress.rows` mọi trang, `ready`, `available`, chi tiết kỹ năng và đột phá, `forge.summary/options`, `endgame.options`, `journey.options`, `daily.rows`, `party_info`). `mobile/src/worker.js` gọi WASM, không còn Pyodide, engine.zip, bridge.py; `mobile/build.py` build WASM và có `--out`. `tests/test_native_mobile.py`: 1.162 view và lệnh so với bridge Python, WASM giống từng byte với native. Chromium, WebKit và cloud giả lập pass trên bản build cục bộ. Đã sửa fixture Iris, `world-test.cjs` pass trên ZIP cục bộ (mục 22). |
| H | [x] | Đã kiểm tra cài sạch, nâng cấp và quay lại portable trên Ubuntu, macOS và Windows. CI 6/6 job qua, thêm Linux Alpine ARM64 cục bộ. Xem mục 23 về số test bỏ qua và phạm vi phát hành. |

## 4. Đợt đầu tiên — engine và mô phỏng offline

### A0 và A1 — chốt hành vi Python

1. Chạy các lệnh ở mục 7 trước khi sửa. Đọc `tests/test_native_core.py`, `tests/test_game.py`, `tests/test_progress.py`, `tests/test_xp.py`, `tests/test_ascend.py`, `tests/test_recovery.py` và `tools/bench_core.py`.
2. Tách thân hàm cũ thành `reference_advance` và `reference_sync` nếu cần. Tránh việc sync tham chiếu gọi ngược dispatcher Rust. Các hàm con trong bản chuẩn cũng phải dùng Python. Chạy riêng tiến trình cho từng backend nếu có đồng thời, tránh đổi biến global giữa các phiên.
3. Thêm `tests/test_native_advance.py`. Tạo game một lần, deep-copy cho từng backend, dùng cùng seed, stamp, timezone, config và chuỗi action. Xóa cache giữa các lượt như benchmark. So cả state trong bộ nhớ và dữ liệu sẽ lưu sau **từng** action, kể cả giá trị trả về, thứ tự log và trường mới hoặc bị xóa. `engine.snapshot()` chỉ tóm tắt một số trường.
4. Khi lệch, in seed, thời gian, action, đường dẫn trường đầu tiên, kiểu và hai giá trị. Giữ fixture nhỏ tái hiện lỗi. Kiểm tra kiểu tuple, Unit, key số và key chuỗi sau khi qua JSON. Kiểm tra riêng việc mutation có giữ các tham chiếu mà UI đang dùng.

### A2 — chuyển vòng lặp thường

- Đề xuất đặt logic thuần ở `core/src/advance.rs`, tách khỏi C ABI trong `core/src/lib.rs`. Tận dụng arena, farm, drops, progress và RNG hiện có. Đưa vào state, thời lượng, cấu hình và dữ liệu thời gian cần thiết. Trả state mới hoặc tập thay đổi đủ để khôi phục chính xác. Giữ trường lạ của save và mod.
- Adapter đề xuất `native.advance` gọi `afk_advance` một lần cho cả khoảng mô phỏng được hỗ trợ. Dùng cùng quy ước cấp phát và `afk_free` như `native.fight`, giải phóng kể cả khi decode lỗi. Tránh dựng danh sách Frame Python cho từng wave. Vẫn giữ dữ liệu cần cho reports và replay.
- Xử lý trên bản sao đến khi thành công. Nếu gặp nhánh chưa hỗ trợ giữa chừng, bỏ toàn bộ kết quả tạm và chạy Python từ state ban đầu đúng một lần. Phân biệt đầu vào chưa hỗ trợ với lỗi logic. Trong verify, báo lỗi khi sai kết quả, ghi số lần fallback và lý do. Thêm test buộc đi qua Rust để fallback không che lỗi.
- `AFK_CORE=python` giữ bản chuẩn. `verify` chạy hai bản độc lập, so rồi áp dụng một kết quả duy nhất. `rust` dùng đường mới khi đủ điều kiện. Kiểm tra thư viện cũ thiếu symbol, thư viện vắng mặt, input quá giới hạn và lỗi decode. Không âm thầm cắt số lớn để ép vừa i64.

### A3 — giữ thứ tự xử lý của engine.advance

| Điểm trong vòng lặp | Điều phải đối chiếu |
|---|---|
| Đầu vào | seconds ≤ 0 hoặc fallen thì advance không đổi state. Cộng pending.seconds, giảm mission còn tối thiểu 0, giữ elapsed cũ để tính thời điểm |
| Kết thúc trận | Điều kiện `elapsed + 1e-7 >= duration`. Tính `_when` từ stamp và thời gian đã dùng trừ phần elapsed cũ. Xóa snapshot, gọi reports.record trước khi cộng thưởng |
| Khi thắng | Hệ số thường 1, elite 2, boss 6. Phân biệt analytics, EXP của team, ví gold/xp và rương pending. Không ghi thưởng hai lần |
| Wave thường và elite | Elite nhân đôi xác suất rương với trần 0.9. Tăng kills trước khi tính coin, key, stone. Cập nhật mastery, waves, count rồi xét seal và tier theo seed. Kiểm tra mốc count chia hết cho 150 |
| Chuyển ải | Áp dụng next_stage đúng lúc. Auto boss cần auto, không gate, best dưới CAP, đủ 5 wave và có key. Thua thường lùi ải hoặc nhận next_stage, xóa chuỗi wave |
| Boss thắng | Chỉ tiêu key khi thắng. Kiểm tra mốc 5, 10, CAP, unique gear, discover, record, frontier, unlock, sách, seal, đá, mastery, coin, log và thông báo onboard |
| Boss thua và hardcore | So gate, loss, tips, reset và depth ở difficulty 4. Hardcore thua đặt fallen, elapsed bằng 0 rồi return ngay. Không chạy phần cập nhật cuối vòng |
| Trận kế tiếp | Kiểm tra `farm_stats_key`, `activity_team`, `effective`, biến thể count % 6 và encounter boss. Tính lại khi level, mastery, album hoặc trang bị thay đổi. Giữ phần thời gian dư và snapshot team |

Đọc thêm `afk_sh/reports.py`, `onboard.py`, `ascend.py`, `forge.py` và các hàm `award`, `roll`, `challenge`, `reset`, `find_stones`, `_apply_keys`, `coins` trong engine. Nếu boss cần logic của B, chuyển phần phụ thuộc đó trước hoặc ghi rõ fallback còn lại. Kiểm tra cả daily.record_task khi hạ quái, thắng boss hoặc mở rương, đặc biệt khi offline qua ngày. Giữ thứ tự rút RNG, seed chuỗi, cách làm tròn và dấu thời gian theo giờ địa phương.

### A4 — sync và ma trận nghiệm thu

`sync(g, now)` tính `dt = max(0, now - stamp)`, chỉ mô phỏng tối đa `3600 * (12 + runes[3])` giây rồi cập nhật stamp bằng `max(stamp, now)`. Thời gian vượt trần không được tính lại ở lần sync sau. Đối chiếu cả khi advance trả về sớm.

| Nhóm | Ca bắt buộc cho đợt A |
|---|---|
| Thời gian | Âm, 0, ngay dưới và trên ngưỡng kết trận, còn dư từ trận trước, nhiều tick nhỏ với cùng lịch gọi ở hai bản |
| Offline | 60s, 3600s, 28800s, đúng trần, vượt trần, rune khác 0, đồng hồ lùi, sync lại cùng now |
| Lịch | Qua thứ Sáu sang thứ Bảy, Chủ nhật sang thứ Hai, kiểm tra coin tại từng _when. Dùng timezone xác định |
| Combat | Thắng và thua thường, elite, boss, hardcore, đội có ô trống, gate, next_stage, đủ hoặc thiếu key, CAP và depth |
| Tiến trình | Count 149 → 150, tăng level giữa phiên, đổi mastery, rương hiếm, seal, unique, mission hết giờ, claim sau offline |
| Tương thích | Save cũ đã migrate, số rất lớn, cấu hình mod, trường lạ, dữ liệu thiếu optional, thư viện cũ. Kiểm tra fallback không cộng thưởng hai lần |

Đo riêng số lần qua ABI và số wave chạy Rust. So thời gian có tính bridge trên cùng máy. Nếu chậm hơn, đo serialize, combat, báo cáo và cập nhật state riêng trước khi tối ưu. Không đặt ngưỡng tốc độ dựa trên máy khác.

## 5. Các đợt tiếp theo

| ID | Mã nguồn cần đọc và công việc | Kiểm chứng |
|---|---|---|
| B | `afk_sh/engine.py` từ claim, upgrade, rune, roll, open_boxes tới equip, salvage, fuse_items. Xem `loot.py`, `forge.py`, `runes.py`, `talents.py`, `ascend.py`, `kits.py`, `forms.py`, `config.py`. Chuyển từng action, giữ ID, thứ tự túi, nguyên liệu, điều kiện mở khóa và rollback | So state và thông báo sau từng lệnh hợp lệ, thiếu tài nguyên, đạt trần, thay đồ và lặp lệnh. Chạy test_runes, test_forms, test_ascend, test_balance, test_expansion |
| C | `daily.py`, `events.py`, `endgame.py`, `journey.py`, `progress.py`, `wheel.py`, `onboard.py`. Kiểm kê action từ CLI và mobile bridge, chuyển luật, giới hạn lượt, reset và nhận thưởng | test_activities, test_events, test_progress. Đồng hồ giả qua ngày, nhận hai lần, hết lượt, lưu và nạp lại |
| D | `engine.save/load/migrate/upgrade_*`, `shared.py`, `cloud.py`, `realtime.py`, `mobile_pair.py`, `cloud.sql`, `pair.sql`. Chuyển lưu cục bộ trước, sau đó khóa phiên, checkpoint, revision, reconcile và pairing. Giữ giao thức hiện có | test_home, test_recovery, test_shared. Thử file hỏng, lỗi ghi, backup, hai terminal, mất mạng, retry và xung đột bằng dữ liệu tạm và mock |
| E | `afk`, `__main__.py`, `cli.py`, `ui.py`, `panels.py`, `statusbar.py`, `battle_view.py`, `bigscene.py`, `dots.py`, `replay.py`, `gallery.py`. Kiểm kê lệnh, stdout, JSON, phím tắt, resize và vòng đời renderer | test_input, test_statusbar, test_wide_battle, test_showcase. So mã thoát, terminal hẹp, J/V, AFK_NO_DOTS, tmux và dọn tiến trình khi thoát |
| F | Xem danh sách include_str trong `renderer/src/main.rs`. Chuyển lần lượt canvas, scene, world, chibi, arena-art, cast, pixel-hud, bram-hd, effects và dots.cjs. Tận dụng surface.rs và effects.rs. Gỡ QuickJS sau khi hết script phụ thuộc | test_native_renderer, test_arena_art, test_pixel_cast, test_choreography, test_vfx. So pixel RGBA cùng kích thước, snapshot và thời điểm trên 10 thế giới, HUD, skill, boss. Đo FPS và RAM |
| G | `mobile/src/{bridge.py,worker.js,game.js,sw.js}`, `mobile/build.py`. Tách logic dùng libc, filesystem và giờ địa phương khỏi lõi portable. Dùng WASM cho action/state, giữ hàng đợi worker, IndexedDB, offline cache, pairing và nâng cấp cache. Kiểm tra nguồn sinh trước khi sửa docs/play | test_mobile, Chromium, WebKit, cloud giả lập và world-test. Mở lại save cũ khi offline, cập nhật service worker, kiểm tra không tải engine.zip hoặc Pyodide |
| H | `pyproject.toml`, `MANIFEST.in`, `Formula/`, `.github/workflows/`, README và hướng dẫn. Kiểm kê các kênh phân phối. Đóng gói binary, asset và WASM. Chỉ gỡ runtime cũ sau khi kiểm tra nâng cấp và có cách quay lại | test_release, test_update, chạy bản cài sạch ngoài repo trên các nền tảng hỗ trợ. Xác nhận CLI và renderer chạy không cần runtime cũ, save cũ đọc được |

B và C cung cấp action cho E và G. D cung cấp lưu trữ cho E. F có thể làm độc lập nếu hợp đồng snapshot ổn định. F và G cùng dùng world.js và chibi.js, giữ nguồn dùng chung cho đến khi cả hai đã chuyển. H thực hiện cuối.

## 6. Điều kiện chuyển mặc định

- Có test chứng minh đường Rust thực sự chạy. Báo riêng số ca chạy Rust, fallback, skip và lỗi. Không dùng kết quả verify của nhánh còn gọi chung Python làm bằng chứng đã chuyển xong.
- Cùng đầu vào phải có cùng kết quả. Không sửa tỷ lệ, công thức, thứ tự tick, định dạng save hoặc nới sai số test để che chênh lệch. Ghi riêng các sai khác hình ảnh và nguyên nhân.
- Chạy lại regression liên quan và toàn bộ suite trước khi chuyển mặc định. Kiểm tra cách quay về bản cũ. Trong giai đoạn song song có thể chọn `AFK_CORE=python` khi mở tiến trình mới.
- Đợt nào chưa chạy được test thì ghi rõ blocker, lệnh tái hiện và phạm vi chưa kiểm chứng. Giữ nguyên dấu [ ] với phần chưa hoàn thành.

## 7. Lệnh kiểm tra từ thư mục gốc

Build lại release trước khi chạy test Python vì test native có thể bị skip hoặc nạp thư viện cũ. Mỗi lần thay đổi Rust hoặc dữ liệu nhúng cần build lại.

```sh
cargo build --release --locked --manifest-path core/Cargo.toml
cargo build --release --locked --manifest-path core/Cargo.toml --examples
cargo test --release --locked --manifest-path core/Cargo.toml
cargo clippy --release --locked --all-targets --manifest-path core/Cargo.toml -- -D warnings
cargo build --release --locked --manifest-path renderer/Cargo.toml
cargo test --release --locked --manifest-path renderer/Cargo.toml
```

Chạy trong shell riêng để biến môi trường tạm không ảnh hưởng phiên chơi.

```sh
(
  set -e
  for mode in python rust verify
  do
    home=$(mktemp -d)
    echo "AFK_CORE=$mode AFK_HOME=$home"
    AFK_HOME="$home" AFK_CORE="$mode" python3 -m unittest discover -s tests -v
  done
)
python3 tools/bench_core.py -n 5200 --verify-only
python3 tools/bench_core.py --offline 60 3600 28800
```

Benchmark hiện tại gọi `advance` trực tiếp trên game mới với seed 6102026 và stamp 1800000000. Nó không kiểm tra trần của sync. Cờ `--verify-only` bỏ qua phần offline nên cần chạy cả hai lệnh. Đối chiếu mốc lịch sử trong [rust-migration.md](rust-migration.md), đo lại trước và sau trên cùng máy.

Khi làm G, kiểm tra dependencies và trình duyệt Playwright. Xem diff sau build vì output có thể cập nhật `docs/play/`.

```sh
npm --prefix mobile run build
npm --prefix mobile test
```

Chạy thêm `mobile/world-test.cjs` với AFK_WEB_URL trỏ tới bản build được phục vụ cục bộ. Kiểm tra URL và cổng của server trước khi chạy. Không dùng bản production để xác nhận thay đổi local.

## 8. Mẫu báo cáo sau mỗi đợt

- ID công việc, commit nền và các file đã sửa
- Action đã chạy Rust, action còn dùng Python hoặc JS, lý do fallback
- Test đã chạy, số pass, fail, skip, ca lệch và seed tái hiện
- Bảng trước và sau gồm workload, số mẫu, median, p95, số lần qua ABI, phiên bản build và máy đo
- Tương thích save, cách quay lại, rủi ro còn mở và việc tiếp theo kèm tên hàm

## 9. Kết quả đợt A (18/12/2026)

Commit nền `43dfb02` cộng các thay đổi chưa commit có sẵn trong working tree. Máy macOS của dự án, Python 3.14.7, rustc 1.100.1, Cargo release. Mọi phép đo chạy trong thư mục tạm.

**File đã sửa hoặc thêm:** `core/src/advance.rs` (mới), `core/src/arena.rs` (`Battle::outcome`, gộp số liệu như `reports.record`), `core/src/random.rs` (twist lười và bảng `init_genrand` tính sẵn, cùng chuỗi số), `core/src/drops.rs`, `core/src/lib.rs` (`afk_advance`), `core/Cargo.toml` và `Cargo.lock` (`serde_json` thêm `preserve_order` để giữ thứ tự khóa như dict Python), `core/examples/advance_bench.rs`, `afk_sh/engine.py` (`advance` thành bộ chọn backend, `reference_advance`, `_advance`, `reference_sync`), `afk_sh/native.py` (`advance_waves`, `merge`, `first_difference`, `STATS`), `tests/test_native_advance.py`, `tools/bench_core.py`.

**Cách chạy:** `AFK_CORE=python` gọi `reference_advance`, mọi hàm con dùng Python. `rust` gọi `_advance` với `native.advance_waves`. Từ wave thứ hai của mỗi lần `advance`, khi trận kế tiếp dùng đội farm, adapter gửi phần save mà wave thường đọc hoặc ghi (`native.WAVE_FIELDS`) cùng đội farm sang `afk_advance`. Rust chạy liên tiếp các wave, mỗi wave gồm pha *plan* (không ghi, có thể dừng) và pha *apply*. Gặp nhánh chưa hỗ trợ thì Rust dừng **trước** wave đó và trả các wave đã xong. Python chạy đúng wave đó rồi gọi lại. Lỗi trong pha apply làm cả lần gọi trả NULL. Khi đó Python không nhận thay đổi nào và tự chạy tiếp từ state ban đầu, nên không cộng thưởng hai lần. `verify` chạy `reference_advance` trên bản sao với backend Python, chạy đường Rust trên state thật, so từng trường bằng `native.compare` rồi giữ một kết quả.

**Lý do Rust trả việc về Python** (đếm trong `native.STATS["stops"]`): `boss` (trận boss), `team` (không dựng được đội trong Rust: hàng kit thiếu, món đồ đang mặc có meta nhưng chưa có danh sách rune, số ngoài miền), `time` (hết thời gian), `fallen`, `input` (save có tuple, khóa không phải chuỗi, số vượt ±2^62 hoặc NaN), `patched` (một hàm engine mà Rust mô phỏng đã bị mod hay test thay thế), `library` (thư viện cũ thiếu `afk_advance`), `rejected` (Rust trả NULL). Ca seed lớn, phần thưởng ≥ 2^62, ngày ngoài miền `localtime_r`, kho chìa thiếu hay `kit_auto` khác bool cũng dừng ở wave đó. Lên cấp và đổi mốc mastery/codex được xử lý ngay trong Rust: `core/src/party.rs` dựng lại đội từ save (bộ đội lưu, đồ ảo từ uid, rune khảm, album, skin, danh hiệu, synergy) rồi gọi `build.rs` như `native.unit`.

**Kiểm chứng:**

- `cargo build/test/clippy --release --locked` cho core và renderer: pass, clippy không cảnh báo.
- `AFK_CORE={python,rust,verify} python3 -m unittest discover -s tests`: 271/271 pass ở cả ba, 0 skip.
- `tests/test_native_advance.py` phủ: tick âm, 0, sát ngưỡng kết trận, 30 tick 0,5 s; sync 60 s, 1 h, 8 h, đúng trần, vượt trần, rune trần khác 0, đồng hồ lùi, sync lại cùng now; thứ Sáu → thứ Bảy và Chủ nhật → thứ Hai theo `Asia/Ho_Chi_Minh`; tự gọi boss, count 149 → 150, CAP, depth ở difficulty 4, hardcore ngã ở wave thường và ở boss, next_stage, gate thủ công, đội có ô trống, elite, mission hết giờ, mastery qua mốc, lên cấp giữa phiên, save đã migrate, thiếu trường tùy chọn, trường lạ, cấu hình mod, số 2^70 (phải giữ ở Python), thư viện trả NULL hoặc thiếu symbol, verify phát hiện sai lệch cố ý. Lượt rust trong ma trận chạy hơn 1.000 wave qua Rust.
- `python3 tools/bench_core.py -n 5200 --verify-only`: 5.200 trận, 342.111 khung hình khớp.
- Một lỗi tìm thấy khi đo: nếu chưa gọi `has_advance` thì ctypes trả con trỏ dạng int và tiến trình crash. Đã sửa bằng cách khai báo kiểu `afk_advance` ngay trong `native.library()`.

**Số đo** (12 lượt, bỏ lượt đầu, đổi thứ tự sau mỗi lượt, game mới seed 6102026, stamp 1800000000; median / p95 ms; rust-wave là đường Rust theo từng wave trước A2, đo cùng lần chạy; lệnh `python3 tools/bench_core.py --offline 60 3600 28800 --sync 172800`):

| Khối lượng | Python | rust-wave | rust (A2–A3) | afk_advance / wave Rust |
|---|---:|---:|---:|---:|
| advance 60 s | 1,72 / 1,79 | 1,47 / 1,51 | 1,00 / 1,15 | 1 / 14 |
| advance 1 h | 53,63 / 54,93 | 46,56 / 48,31 | 27,54 / 28,30 | 4 / 974 |
| advance 8 h | 452,11 / 455,11 | 372,91 / 374,31 | 226,64 / 228,79 | 5 / 9.083 |
| sync 48 h (trần 12 h) | 677,30 / 678,97 | 561,64 / 569,96 | 339,81 / 341,14 | 5 / 13.778 |

8 giờ offline nhanh hơn Python 49,9% và nhanh hơn đường từng wave 39,2%, cùng máy và cùng lần chạy. Lúc A0 (trước khi sửa) đường rust mất 538,85 ms cho 8 giờ, Python 572,47 ms; lần đó máy tải nặng hơn nên chỉ so trong cùng lần chạy. Trong Rust, một wave tốn khoảng 25–34 µs, phần lớn là năm lần seed MT19937 kiểu CPython cho xu, chìa, đá, seal và rương.

**Còn ở Python sau đợt A:** trận boss (thắng: đồ unique qua `roll`, `discover`, `onboard.announce`, `ascend.on_boss`; thua: `reports.defeat`; cả hai gọi `reset` → `best_stage`), wave đầu tiên của mỗi lần `advance` (đội có thể là snapshot của trận dở) và các tick ngắn khi chơi trực tiếp. Đội cuối cùng lưu vào `snapshot` vẫn do Python dựng lại sau khi Rust trả về. Chuyển boss cần roll đồ và `best_stage` của B.

## 10. Kết quả đợt B (một phần, 18/12/2026)

**File:** `core/src/actions.rs` (mới), `core/src/party.rs` (thêm `profile_with`, `rating`, ghi nhận danh sách rune), `core/src/progress.rs` (`Bonuses` serialize), `core/src/lib.rs` (`afk_action`), `afk_sh/engine.py` (mỗi action thành bộ chọn backend + `reference_*`), `afk_sh/native.py` (`action`, `dispatch`, `rehome`, `merge` giữ danh tính phần tử), `tests/test_native_actions.py`.

**Cách chạy:** `engine.claim/upgrade/rune/fuse_keys/changed/equip/equip_best/salvage` gọi `native.dispatch`. Ở `python` hàm gọi thẳng `reference_*` và không import `native`, nên bản Pyodide không cần ctypes. Ở `rust`, adapter gửi cả save (trừ khóa bắt đầu bằng `_`, snapshot trận dở được giữ ở Python) sang `afk_action`. Rust trả save mới và đúng chuỗi thông báo, hoặc NULL để Python tự chạy bản chuẩn. `verify` chạy bản chuẩn trên bản sao với backend Python, so từng trường và chuỗi trả về. Món đồ chuyển giữa túi và ô trang bị được gắn lại đúng đối tượng Python cũ (`native.rehome`). `profile` trong Python thêm `"runes": []` vào meta món đang mặc khi save có rune bag. Rust ghi lại các vị trí này và áp dụng trước khi bất kỳ món nào di chuyển, cho kết quả giống hệt.

**Kiểm chứng:** `tests/test_native_actions.py` gồm 18 kịch bản: save mới, giàu tài nguyên, giữa game, 5 mức ưu tiên farm, ghim ải, đang đánh boss, kỹ năng thủ công, trận dở có snapshot, trần rune, thiếu kho chìa, đồ từ 54 rương có seed, tướng cấp thấp, món khóa, đồ cần cấp cao hơn (attune), rune bag. Mỗi lệnh so state, JSON và thông báo ở python/rust/verify. Cả 18 kịch bản đều chạy hoàn toàn qua Rust, không có fallback. Có thêm test thư viện trả NULL, số quá i64 và verify bắt lệch cố ý. 275/275 test pass ở python, rust, verify. Clippy không cảnh báo.

**RNG toàn cục:** `open_boxes` gửi `random.getstate()` (624 từ và vị trí) sang Rust. `Random::from_python` / `python_state` nạp và xuất lại, sau đó Python gọi `setstate`. `verify` so cả state RNG sau lệnh. `random`, `randint`, `choice`, `choices` được ghim vào giá trị CPython 3.14 trong test Rust. Món rơi vào túi là chính đối tượng trong `g["bag"]` (`native.relink`). Ngày ghi trên đồ và nhiệm vụ lấy từ `forge.date` và `daily.today()` phía Python, nên đồng hồ giả trong test vẫn có hiệu lực. `tests/test_native_actions.py` thêm 3 kịch bản rương: thường, boss, tái chế khi đã có đồ, xếp hạng, có rune bag. Cả ba chạy hết qua Rust.

**fuse_items:** RNG riêng `Random(f"{seed}/fuse/{kills}/{len(bag)}")` dùng `Random::text`. `roll_at` giữ lần rút `randrange(4)` của tham số mặc định `heroes=4`. Có 2 kịch bản: 19 lệnh ghép trên túi 180 món, gồm món khóa, thiếu `source_level` và lọc theo `indices`, cùng một kịch bản đồ kiểu cũ 7 phần tử.

**Việc tiếp theo cho B:** đã xong. Trận boss trong `advance` ở mục 12, `ascend`, `kits`, `forms` ở mục 13, `forge.py` và `runes.py` ở mục 14.

## 11. Phần chưa làm

B đã xong (mục 14). `talents.py` chỉ còn hàm đọc chỉ số (Rust đã có ở `progress::Training`) và `talents.breakthrough` kiểu cũ. Chỉ `tests/test_events.py` gọi hàm này nên giữ Python.

C đã chuyển các action không có trận đánh của `events.py` và `daily.claim_task` (mục 15). Phần C còn lại, theo thứ tự đề xuất:

1. **Trả kết quả trận cho replay.** `daily.fight`, `ascend.apex`, `runes.run` lần đầu (`floor > dungeon_best`) và các trận trong `progress.act` (tháp, boss tuần) đều nối `(tiêu đề, ải, boss, a, key)` vào `battles`, với `a` là kết quả `arena.fight` gồm danh sách Frame. Cần một reply mới của `afk_action` mang kết quả trận (dạng `native.fight` đã có), rồi Python dựng lại `a` cho replay. Làm chung một lần cho cả bốn chỗ.
2. **`daily.fight` và `open_chest`.** Rương boss ngày dùng `prize` (sách, đá, điểm KN, ngọc, mảnh, xu, thú, danh hiệu) và `legendary` (`e.roll` theo mục tiêu, vòng `forge.ascend` tới Huyền thoại, dòng huyền thoại). Đã có sẵn trong Rust: `roll_at`, `ascend_item`, `add_shards`, `log`, `record_task`. Cần thêm `ascend.today_mark`, `add_mark`, `add_omni`, `foes.daily_key`.
3. **`endgame.py`, `journey.py`, `wheel.py`, `onboard.py`** và phần ghi state của `progress.act` (viễn chinh, reset). Kiểm kê lại action từ `progress.act` và `mobile/src/bridge.py` trước khi chuyển.

D, E, F, G, H chưa bắt đầu. Ước lượng theo mã hiện có:

- Phần C còn lại khoảng 2.500 dòng Python (`daily.fight`, `endgame`, `journey`, phần ghi của `progress`, `wheel`, `onboard`).
- D gồm lưu cục bộ, khóa phiên, đồng bộ Supabase và pairing (`shared`, `cloud`, `realtime`, `mobile_pair`).
- E khoảng 5.000 dòng giao diện terminal.
- F cần viết lại khoảng 3.500 dòng JS vẽ hình bằng Rust và so pixel.
- G cần B, C, D xong trước vì WASM phải thay toàn bộ `bridge.py`. Rustup đã có target `wasm32-unknown-unknown`. `advance.rs` dùng `localtime_r` nên bản web cần nhận lịch từ JS.

Phần đã chuyển vẫn được gọi qua Python: Python khởi chạy game, giữ save và vẽ giao diện. QuickJS vẫn chạy mã vẽ. Web vẫn dùng Pyodide và JS cho DOM, worker, IndexedDB, service worker.

## 12. Kết quả hoàn tất A3: trận boss trong Rust (18/12/2026)

**File:** `core/src/advance.rs` (`Loop::boss`, `Loop::boss_won`, `Loop::grant` tách từ `apply`, `discover`; `Segment.party` thành tùy chọn; `Done.prizes`, `Done.bosses`), `core/src/arena.rs` (`Battle::defeat`, `round_tenth` làm tròn như `round(x, 1)` của Python), `core/src/actions.rs` (`best_stage` dùng chung), `afk_sh/native.py` (`WAVE_FIELDS` thêm `unlocked album record fresh omni loss`, `TEAM_FIELDS` thêm `pin`; `wave_names` thêm `monster`, `open_at`, `traits`, `elements`; payload thêm `stamp_day`, `compensated`; `_mirrored` thêm các hàm boss; `STATS["bosses"]`), `afk_sh/engine.py` (`_advance`: cờ `handoff` thay `from_party`), `tests/test_native_advance.py` (`boss_scenarios`, `test_boss_runs_in_rust`, `test_boss_unique_item_from_rust`).

**Cách chạy:** khi `g["boss"]` bật trong vòng lặp Rust (tự gọi boss sau wave thường, hoặc Python giao lại ngay ở boss), `Loop::boss` chạy trận trên bản sao state. Thắng: thưởng ×6, EXP, đồ unique ở ải chia hết cho 10 (`Random("{seed}/{count}/{cycles}/{item_level}")`, `roll(boss=True)`, `unique`, `origin`, `discover`), trừ chìa, `best`, `onboard.announce` (`fresh` và log), `record`, `frontier`, rương boss, ví, nhiệm vụ ngày, `books`, `ascend.on_boss`, đá boss, mastery +5, xu, log. Thua: `reports.defeat` dựng lại từ log Rust, gate, log. Hardcore thua đặt fallen. Sau đó depth ở difficulty 4, `reset` với `best_stage`, dựng lại đội farm. Lỗi bất kỳ bỏ bản sao, Rust dừng trước trận đó và Python chạy đúng trận đó. Món unique trả về trong `prizes`, Python nối vào `g["bag"]` theo thứ tự rơi. Python xây lại đội farm của mình khi `bosses > 0`. Python chỉ giao cho Rust khi `e` đã dựng trong vòng lặp (`handoff`), không giao wave đầu có thể dùng snapshot trận dở.

**Kiểm chứng:**

- `cargo build/test/clippy --release --locked` cho core và renderer: pass, clippy không cảnh báo. Thêm test Rust `python_round_tenth`.
- `AFK_CORE={python,rust,verify} python3 -m unittest discover -s tests`: 277/277 pass ở cả ba, 0 skip.
- Ma trận thêm 6 kịch bản boss: ải 20 có đồ unique và mở 4 tính năng khi đã có `fresh`, ải 29–30 có `pin` và chưa có `fresh`, đội có đồ và ưu tiên vàng, thua boss ở ải 7, 20, 29. Mỗi kịch bản so với Python ở rust, verify và rust giới hạn 1 hoặc 3 wave mỗi lần gọi. `test_boss_runs_in_rust` khẳng định `STATS["bosses"]` tăng ở mọi kịch bản (12, 2, 3, 1, 1, 1 trận) và trận thua ghi `loss`.
- `python3 tools/bench_core.py -n 5200 --verify-only`: 5.200 trận, 342.111 khung hình khớp.

**Số đo** (cùng lệnh và cách đo như mục 9, median ms; máy tải dao động nên p95 lần này không dùng để so):

| Khối lượng | Python | rust-wave | rust | afk_advance / wave Rust | Lý do dừng |
|---|---:|---:|---:|---:|---|
| advance 60 s | 1,73 | 1,45 | 1,10 | 1 / 14 | time |
| advance 1 h | 53,34 | 46,55 | 26,01 | 1 / 977 | time |
| advance 8 h | 468,02 | 394,04 | 228,56 | 1 / 9.087 | time |
| sync 48 h (trần 12 h) | 676,54 | 561,05 | 337,95 | 1 / 13.782 | time |

Trước đợt này 1 giờ cần 4 lần gọi và 8 giờ cần 5 lần, dừng ở `boss`. Thời gian gần như không đổi vì trận boss chỉ chiếm vài wave trong hàng nghìn wave.

**Còn ở Python trong `advance`:** wave đầu tiên của mỗi lần gọi (đội có thể là snapshot trận dở), tick ngắn khi chơi trực tiếp và các ca dừng ở mục 9 (`input`, `patched`, `library`, `rejected`, số ngoài miền). Đội cuối lưu vào `snapshot` vẫn do Python dựng. Bỏ được wave đầu khi Rust nhận snapshot qua `arena.revive_unit`.

## 13. Kết quả đợt B tiếp theo: kỹ năng, hình thái, đột phá (18/12/2026)

**File:** `core/src/actions/heroes.rs` (mới: `learn`, `place`, `choose`, `reset_kit`, `pin_form`, `ascend`, `toggle_omni`, `trade_dust`, cùng `milestone`, `missing`, `cleared`, `climb`, `release`, `share_exp`, `log`), `core/src/actions.rs` (`mod heroes`, `Request.day`, nhánh mới trong `Request::run`), `core/src/party.rs` (`Data.kit`, `Data.element` công khai, thêm `Data.forms`, `Data.difficulty`), `core/src/skills.rs` (`data` dùng chung, lựa chọn Thức tỉnh có `name`/`desc` như `kits.AWAKEN`), `core/src/progress.rs` (trường `Milestone` công khai), `afk_sh/kits.py` (`learn/place/choose/reset` thành bộ chọn backend + `reference_*`; `reference_auto` và `reference_learn` gọi thẳng bản chuẩn), `afk_sh/forms.py` (`pin` + `reference_pin`), `afk_sh/ascend.py` (`advance/toggle_omni/trade_dust` + `reference_*`), `afk_sh/native.py` (`team_data` gửi `forms`, `difficulty`; `trade_dust` gửi ngày `ascend.datetime.date.today()`; `_action_mirrored` thêm các hàm kits, forms, ascend, `engine.log`, `reference_changed`, `reference_xp_limit`), `tests/test_native_heroes.py` (mới).

**Cách chạy:** giống mục 10. `python` gọi thẳng `reference_*`, không import `native`, nên Pyodide không đổi. `rust` gửi cả save sang `afk_action`. Đột phá trong Rust tự tính giá mốc bằng `progress::milestone` (cùng hàm `ascend.cost` dùng ở rust/verify), kiểm tra đủ cấp, ải, vàng, huy hiệu, tinh chất, mảnh (kèm vạn năng khi bật tự bù), hồn tinh, rồi trừ tài nguyên, `release` EXP giữ, `kits.auto`, `changed`, `log`. Rust trả NULL để Python tự chạy khi: hàng `kit` ngắn hơn số tướng (Python sẽ thêm hàng), id kỹ năng không có dạng `a<số>`/`p<số>`, chỉ số hình thái ngoài 0–4, ghim hình thái là bool hoặc số thực, cấp ngoài 1–100.000, lịch đổi bụi sai dạng, hoặc có hàm trong danh sách mirror bị mod hay test thay thế.

**Kiểm chứng:**

- `cargo build/test/clippy --release --locked` cho core và renderer: pass, clippy không cảnh báo. Thêm test Rust `skill_ids`.
- `AFK_CORE={python,rust,verify} python3 -m unittest discover -s tests`: 282/282 pass ở cả ba, 0 skip.
- `tests/test_native_heroes.py` gồm 14 kịch bản, 114 action: save mới, kỹ năng ở Lv60 tới hết sách, tháo lắp đủ ô, nâng cấp và đổi nâng cấp tốn ngọc, Thức tỉnh khi đã và chưa trùng sinh, thiếu trường `books`, nội tại đạt trần, ghim hình thái theo đột phá, trùng sinh và bỏ ghim, save không có `breaks`, đột phá thường, mốc lớn có tinh chất và mảnh vạn năng, tắt tự bù, trùng sinh, EXP giữ chuyển thành EXP chung, log lặp, đổi bụi tới hết lượt, thiếu mọi loại tài nguyên, mốc Abyss Lv520. Mỗi bước so state, JSON và thông báo ở python/rust/verify. Ở rust, cả 114 action chạy qua Rust, không fallback. Có thêm test thư viện trả NULL, hàng `kit` thiếu (Rust từ chối, Python thêm hàng), hàm `kits.cap` bị thay thế và verify bắt lệch cố ý.
- `python3 tools/bench_core.py -n 5200 --verify-only`: 5.200 trận, 342.111 khung hình khớp.

**Số đo** (200 lượt, save mới dựng mỗi lượt, median / p95 ms, có tính bridge):

| Action | Python | rust |
|---|---:|---:|
| `kits.learn` | 0,006 / 0,006 | 0,436 / 0,573 |
| `forms.pin` | 0,001 / 0,001 | 0,438 / 0,650 |
| `ascend.advance` | 0,280 / 0,291 | 0,445 / 0,536 |

Đường Rust chậm hơn vì mỗi action JSON hóa cả save hai chiều, phần logic chỉ vài µs. Vẫn dưới 1 ms mỗi lệnh nên người chơi không nhận ra. Mục đích của đợt này là đưa luật sang core để dùng cho E và G (WASM nhận save một lần), không phải tăng tốc. Nếu cần nhanh hơn trước G, chỉ gửi các trường action đọc như `native.WAVE_FIELDS`.

**Còn ở Python sau đợt này:** `forge.py`, `runes.py`, `talents.breakthrough` kiểu cũ, các hàm đọc dùng cho giao diện (`kits.describe`, `ascend.stock`, `ascend.missing` khi vẽ bảng) và `ascend.apex` (trận boss ngày, thuộc C). Python vẫn khởi chạy, giữ save, vẽ giao diện.

## 14. Kết quả hoàn tất B: lò rèn và rune (19/12/2026)

**File:** `core/src/actions/gear.rs` (mới: `forge`, `ascend_item`, `line_work`, `attach`, `stones`, `put_in`, `take_out`, `auto_runes`, `salvage_runes`, `enhance_rune`, `dungeon`, `seal_drop`, cùng `Tables::roll`, `rune_drop`, `score`, `rune_name`, `shuffle`, `choices` trọng số thực, `fmt_g` như `f"{x:g}"`, `fsum` như `sum()`), `core/src/actions.rs` (`mod gear`, `Game.gear`, `Request.gear`, `Reply.at`, mọi action có `random` đều trả lại state RNG), `core/src/items.rs` (`add_line` dùng chung), `afk_sh/forge.py` (`apply`, `ascend` thành bộ chọn backend + `reference_apply`, `reference_ascend`, `reference_line_work`; `line_work` giữ làm tên cũ), `afk_sh/runes.py` (`enhance`, `put_in`, `take_out`, `auto`, `salvage_low`, `run` + `reference_*`), `afk_sh/native.py` (`GEAR`, `gear_tables`, `locate`, `locate_rune`, `_rune_lists`, `_relink_runes`; `action` nhận `rng` và `pin`; `dispatch` nhận `wire`, `rng`, `pin`; `rehome` nhận `pinned` và nhận lại món theo vị trí), `tests/test_native_gear.py` (mới).

**Cách chạy:** giống mục 10. Ở `python` các hàm gọi thẳng `reference_*` và không import `native`, nên Pyodide không đổi. Các action này nhận đối tượng món đồ hoặc rune, nên adapter tìm vị trí của chính đối tượng đó trong save và gửi vị trí sang Rust: `["gear", h, s]`, `["bag", n]`, `["rune_bag", n]` hoặc vị trí món + ô rune. Nếu đối tượng không nằm trong save đúng một lần, Python tự chạy và ghi `action-unplaced:<tên>`, ví dụ `daily.legendary` thăng phẩm món chưa bỏ vào túi. Rust trả `at`, vị trí món sau lệnh (Thêm sao có thể xóa bản trùng đứng trước món trong túi). Adapter ghi kết quả vào đúng đối tượng cũ nên `focus` của UI vẫn trỏ đúng món. Rune di chuyển giữa túi và ô được gắn lại đúng đối tượng dict cũ (`_relink_runes`).

RNG: `forge.apply` gửi state của `random` toàn cục vì đổi dòng, khắc và thăng phẩm rút từ đó. `forge.ascend(g, i, rng)`, `runes.enhance` và `runes.run` gửi state của `random.Random` được truyền vào, hoặc của `Random()` mới tạo trong bộ chọn như bản cũ. Sau lệnh Python gọi `setstate`. `verify` chạy bản chuẩn trên bản sao `(g, args)` bằng cùng điểm bắt đầu của RNG, khôi phục RNG, chạy Rust rồi so state, thông báo và state RNG.

Rust trả NULL để Python tự chạy khi: món chỉ có 6 trường hoặc meta không phải dict (Python ghi vào dict tạm), phẩm âm (Python đếm từ cuối danh sách), dòng chỉ số là số thực, giá trị cần in theo `:g` ngoài khoảng 1e-4 đến 1e5 hoặc dài hơn 6 chữ số, `randint` rỗng hoặc chia cho 0 khi tinh luyện, tầng hầm ngục chưa qua (cần đánh), hoặc có hàm trong danh sách mirror bị thay thế.

**Lỗi có sẵn trong bản Python, giữ nguyên:** tinh luyện một dòng có giá trị lớn hơn `hi + (hi - lo) // 2` nhưng chưa tới `round(hi * 1.5)` làm `randint(v, upper)` báo `ValueError` sau khi đã trừ Đá tinh luyện. Dòng có thể vào khoảng này sau vài lần tinh luyện (ví dụ Tốc đánh 4–14: 19 → 20 → lỗi). Rust từ chối nên Python chạy và báo cùng lỗi. `test_refine_past_the_roll_range_fails_in_both` ghim hành vi này. Muốn sửa luật thì sửa cả hai bản trong một thay đổi riêng.

**Kiểm chứng:**

- `cargo build/test/clippy --release --locked` cho core và renderer: pass, clippy không cảnh báo. Thêm test Rust `python_shuffle`, `python_float_choices`, `python_format_g` với giá trị lấy từ CPython 3.14.
- `AFK_CORE={python,rust,verify} python3 -m unittest discover -s tests`: 290/290 pass ở cả ba, 0 skip.
- `tests/test_native_gear.py` gồm 13 kịch bản, 170 lệnh: cường hóa, lên sao (bản trùng đứng trước món, bản trùng mạnh hơn, không có bản trùng), khóa/mở khóa, thăng phẩm thành công và thất bại có bảo hiểm tới Thần thoại, thiếu khóa `stones`, đổi dòng bằng đá rồi bằng bụi, khắc dòng, tinh luyện tới trần, món kiểu cũ 5 và 7 trường, `forge.ascend` với RNG riêng, khảm/tháo qua `forge.apply` và `runes`, ô trống/đầy/đồ Thường, `auto` cho đội, cường hóa rune trong túi và trong ô tới +10, thiếu vàng/bụi, phân giải theo cấp sao (giữ Ngộ Đạo), quét Hầm Rune và Đền Huy hiệu ở mọi tầng, hết vé, vé ngày cũ. Mỗi bước so state, JSON, thông báo và state RNG ở python/rust/verify. Ở rust cả 170 lệnh chạy qua Rust, không fallback. Có thêm test: món vẫn là cùng đối tượng sau lên sao, thăng phẩm, khảm, tháo, cường hóa rune; rune tháo ra vẫn là dict cũ; trận hầm ngục lần đầu và món ngoài save chạy Python; thư viện trả NULL; hàm `runes.score` bị thay thế; verify bắt lệch cố ý.
- `python3 tools/bench_core.py -n 5200 --verify-only`: 5.200 trận, 342.111 khung hình khớp.

**Số đo** (200 lượt, save mới mỗi lượt, median / p95 ms, có tính bridge):

| Action | Python | rust |
|---|---:|---:|
| `forge.apply` cường hóa | 0,003 / 0,003 | 0,388 / 0,410 |
| `forge.apply` đổi dòng | 0,003 / 0,004 | 0,384 / 0,406 |
| `runes.auto` (13 rune) | 1,043 / 1,077 | 1,743 / 1,871 |
| `runes.enhance` | 0,007 / 0,008 | 0,527 / 0,596 |
| `runes.run` quét tầng | 0,014 / 0,016 | 0,370 / 0,387 |

Giống mục 13: đường Rust chậm hơn vì JSON hóa cả save hai chiều. `auto` gọi `changed` sau mỗi rune ở cả hai bản. Mọi lệnh vẫn dưới 2 ms.

**Còn ở Python sau đợt này:** trận hầm ngục lần đầu, các hàm chỉ đọc dùng cho giao diện (`forge.options`, `summary`, `rune_rows`, `runes.mods`, `skill_bonus` khi vẽ). `runes.normalise` khi nạp save thuộc D. Python vẫn khởi chạy, giữ save, vẽ giao diện. Việc tiếp theo là C, bắt đầu từ `daily.py` và `events.py`. Nên chuyển trận hầm ngục lần đầu cùng `ascend.apex` vì cả hai cần trả kết quả trận cho replay.

## 15. Kết quả đợt C đầu tiên: hoạt động không có trận đánh (19/12/2026)

**File:** `core/src/actions/events.rs` (mới: `star_up`, `quest`, `finish_quest`, `unlock`, `add_shards`, `spin`, `spins`, `shop`, `buy`, `forged`, `measure`, `feat`, `wardrobe`, `claim_task`, `chest`), `core/src/actions.rs` (`mod events`, `Request.events`, `Game.events`, nhánh mới trong `Request::run`), `core/src/actions/heroes.rs` (`log` dùng chung), `afk_sh/events.py` (`star_up`, `finish_quest`, `spin`, `spins`, `buy`, `feat` và nhánh tủ đồ của `act` thành bộ chọn backend + `reference_*`; `MEASURES` ghi lại 6 hàm đo của `FEATS`), `afk_sh/daily.py` (`claim_task` + `reference_claim_task`), `afk_sh/native.py` (`EVENTS`, `event_tables`, `_stream_patched`; `RANDOM` thêm `spins`; `DATED` thêm `spin`, `claim_task`; `_action_mirrored` thêm các hàm events, daily và `engine.chest/item_level/owned`), `tests/test_native_events.py` (mới).

**Cách chạy:** giống mục 10. Ở `python` các hàm gọi thẳng `reference_*`, không import `native`. Bảng skin, danh hiệu, khung tên, thành tựu, phần quà, thú, nhiệm vụ ngày/tuần và mốc điểm được gửi từ Python mỗi lần gọi, nên mod sửa bảng vẫn được tôn trọng. `events.week()` chạy ở Python, Rust nhận skin nổi bật và danh hiệu tuần. `spins` rút từ `random` toàn cục, `spin(g, rng)` rút từ stream được truyền vào. Sau lệnh Python gọi `setstate`. `spins` trả `[thông báo, quà]` để adapter ghi lại `events.LAST` cho hoạt ảnh vòng quay. Thần khí từ vòng quay được nối vào `g["bag"]` theo thứ tự rơi, ngày ghi trên đồ lấy từ `forge.date.today()`.

Rust trả NULL để Python tự chạy khi: chỉ số âm hoặc số thực (Python đọc từ cuối danh sách), hàng thành tựu không đủ 6 hoặc hàm đo trong `FEATS` bị thay (so với `events.MEASURES`), skin chỉ tới hàng ngoài `every_skin`, tướng ngoài danh sách, thiếu khóa mà Python sẽ báo lỗi, hoặc có hàm trong danh sách mirror bị thay. **Mới:** `_stream_patched` phát hiện khi test hay mod thay một hàm rút số (`choices`, `random`, …) trên instance `Random` hoặc trên module `random`. Khi đó Python tự chạy. Kiểm tra này áp dụng cho mọi action nhận RNG, gồm cả `forge`, `runes` và `open_boxes`. Trước đây `test_balance.test_wheel_no_dust_even_with_everything_unlocked` (vá `rng.choices`) sẽ cho kết quả khác nếu đi qua Rust.

**Hành vi Python giữ nguyên:** `buy` mảnh cho tướng ngoài danh sách vẫn trừ xu rồi báo `IndexError` (Rust từ chối trước khi ghi, Python chạy và báo cùng lỗi, `test_fallback` ghim hành vi này). `finish_quest` vẫn tăng `step` từ giá trị đã lưu, không từ bước đã bỏ qua các tướng đã mở.

**Kiểm chứng:**

- `cargo build/test/clippy --release --locked` cho core: pass, clippy không cảnh báo.
- `AFK_CORE={python,rust,verify} python3 -m unittest discover -s tests`: 300/300 pass ở cả ba, 0 skip.
- `tests/test_native_events.py` gồm 8 kịch bản, 182 action ở ma trận chính, cùng 3 lượt ép bảng quà (danh hiệu, skin siêu hiếm, thú, thần khí): save mới, giàu tài nguyên (tăng sao tới tối đa, đủ 6 thành tựu mở tướng, 6 mốc danh hiệu, bật/tắt khung tên, 160 lượt quay, mua mọi món), bảo đảm tướng siêu hiếm ở lượt 60 với ô đội trống, đã có mọi skin/danh hiệu/thú, thú gần tối đa và thiếu trường `books`, nhận mọi nhiệm vụ ngày/tuần và mốc 40–140 điểm (có rương Thiên), ngày cũ, trang lạ. Mỗi bước so state, JSON, thông báo, `events.LAST`, state của `random` toàn cục và của stream riêng ở python/rust/verify. Ở rust mọi action chạy qua Rust, không fallback. Có thêm test thần khí là đúng đối tượng trong túi, stream bị vá chạy Python, `FEATS` bị vá chạy Python, thư viện trả NULL và verify bắt lệch cố ý.
- `python3 tools/bench_core.py -n 5200 --verify-only`: 5.200 trận, 342.111 khung hình khớp.

**Số đo** (200 lượt, save mới mỗi lượt, median / p95 ms, có tính bridge):

| Action | Python | rust |
|---|---:|---:|
| `events.star_up` | 0,048 / 0,052 | 0,382 / 0,406 |
| `events.buy` | 0,013 / 0,014 | 0,333 / 0,349 |
| `events.spins(10)` | 0,022 / 0,055 | 0,440 / 0,540 |
| `daily.claim_task` | 0,003 / 0,003 | 0,328 / 0,345 |

Giống mục 13 và 14: chậm hơn vì JSON hóa cả save hai chiều, mọi lệnh dưới 1 ms.

**Còn ở Python sau đợt này:** mọi hoạt động có trận đánh (xem mục 11), các hàm chỉ đọc cho giao diện (`events.rows`, `shop` khi vẽ, `star_details`, `daily.rows`, `task_rows`, `details`), `ascend.trade_dust` vẫn qua đường Rust có sẵn từ mục 13. Python vẫn khởi chạy, giữ save, vẽ giao diện.

## 16. Kết quả đợt C tiếp theo: hoạt động có trận đánh (19/12/2026)

**File:** `core/src/actions/fights.rs` (`daily.fight`, `ascend.apex`, `runes.run` lần đầu), `core/src/actions/endgame.rs` (trang `sets`, `filter`, `badges`, `report`, `codex`, `difficulty`, `ruins` gồm hành trình di tích, `rush`, `vault`, `mirror`, `world` của `endgame.act`; `pets`, `trip`, `stage`, `loss`, `orders`, `legacy`, `tower` của `progress.play`; `tower_season`), `afk_sh/endgame.py` (`act`, `tower_season` thành bộ chọn + `reference_*`; `NATIVE` liệt kê các trang chạy Rust), `afk_sh/progress.py` (`play` + `reference_play`, `PLAY`), `afk_sh/native.py` (`_journey`, `clone`), `tests/test_native_fights.py`, `tests/test_native_endgame.py` (mới).

**Ba lỗi verify đã sửa:**

- `test_expansion.test_journey_save_continue_and_daily_reward`: sau khi nạp save từ JSON, `party` của hành trình là list. `journey.act` luôn ghi lại `party` thành tuple Unit khi thêm di vật, nhưng `_journey` giữ list nếu `party` cũ là list. Giờ `_journey` xem `party` bị ghi lại khi `relics` dài thêm, khi đó luôn dựng tuple Unit, kể cả khi giá trị không đổi.
- `test_v160.test_auto_tower_keeps_stance_and_stops` và `test_activities.test_hidden_battle_keeps_controls_and_menus`: UI gọi `tower_season` trên bản xem `dict(g, _catalog=…)`. `verify` deep-copy cả `_catalog` nên so hai đối tượng khác nhau. Rust không thấy khóa `_`, nên `native.clone` giờ dùng chung giá trị dưới khóa `_` của save thay vì sao chép.

**Kiểm chứng:**

- `AFK_CORE={python,rust,verify} python3 -m unittest discover -s tests`: 322/322 pass ở cả ba, 0 skip. Một lượt verify gặp 2 lỗi ở `test_bram_live`/`test_pixel_cast` do `afk_sh/bram.py` đang được sửa ngoài đợt này (traceback cho hai nội dung khác nhau ở cùng dòng). Chạy lại sau đó pass ở python và verify.
- `tests/test_native_endgame.py` gồm 17 kịch bản: lưu/dùng đội hình (ô trống, tướng đang viễn chinh, bật/tắt tự đổi), bộ lọc, danh hiệu, đổi độ khó (chưa mở, đang chơi, đổi qua lại), di tích thường và khó thắng đủ 5 phòng, thua phòng 1, hành trình thắng tới Người canh cổng, hành trình có mua ở thương nhân, nghỉ ở suối, chọn sai, hành trình thua, boss rush/kho báu/đấu gương/boss tuần thắng, thua và nhận lại trong kỳ, thú (chưa mở, thiếu bụi, nâng, đổi), viễn chinh (cử, đang đi, nhận), ghim ải, chiến thuật, di sản (hết điểm, hoàn điểm), đánh lại boss từ báo cáo thua, tháp (tập khi chưa qua tầng, thắng ba kiểu, quét, hết tầng để quét, thua), mùa tháp mới. Mỗi bước so state, JSON, thông báo, state `random` và trận cho replay ở python/rust/verify. Ở rust mọi action chạy qua Rust, không fallback. Thêm test: hành trình nạp lại từ JSON (bắt được lỗi `_journey` cũ), `party` là tuple Unit, `_catalog` dùng chung khi verify, thư viện trả NULL, verify bắt lệch cố ý.
- `python3 tools/bench_core.py -n 5200 --verify-only`: 5.200 trận, 342.111 khung hình khớp. Không đổi Rust trong lượt sửa này nên không chạy lại cargo; lần build/test/clippy trước đó sạch.

**Còn lại của C:** xem mục 17.

## 17. Kết quả đợt C: hướng dẫn tân thủ, rà soát phần còn lại (19/12/2026)

**File:** `core/src/actions/onboard.rs` (mới: `onboard_check`, `onboard_seen`, `truthy` theo Python), `core/src/actions.rs` (`mod onboard`, hai nhánh `onboard_check`, `onboard_seen`), `afk_sh/onboard.py` (`check`, `seen` thành bộ chọn + `reference_check`, `reference_seen`; `CHECKS` ghi lại 7 hàm kiểm tra của `STEPS`), `afk_sh/native.py` (`_action_mirrored` thêm hàm của endgame, journey, `progress.stages/reference_play`, tactics, `engine.reset/challenge/gear_ids/wear_ids` và onboard), `tests/test_native_onboard.py` (mới).

**Cách chạy:** `check` chỉ gọi Rust khi hướng dẫn còn bước, `seen` chỉ gọi khi trang có dấu ✦. Ngoài hai trường hợp đó lệnh không ghi gì nên Python trả ngay, không qua ABI (UI gọi `check` sau mỗi phím). Câu chữ các bước gửi từ Python mỗi lần gọi nên mod đổi chữ vẫn đúng. Nếu mod thay hàm kiểm tra trong `STEPS` (khác `CHECKS`) thì Python tự chạy và ghi `action-steps:onboard_check`. Rust trả NULL khi `tutorial` âm (Python đọc `STEPS[-1]`), không phải số nguyên, `tally.chests` không phải số nguyên hoặc `fresh` không phải list.

**Sửa thiếu sót của mục 16:** danh sách `_action_mirrored` chưa có các hàm Python mà `endgame.rs` chép lại (`tower_reward`, `ruin_choices`, `boosted`, `journey.act`, …). Trước đây mod hoặc test thay các hàm này sẽ bị Rust bỏ qua. Giờ Python tự chạy trong trường hợp đó.

**Để lại có chủ đích:**

- Nút xóa save (`reset` trong `progress.act`): bộ đếm 10 giây dùng `time.monotonic` cho UI. `engine.reset_save` sao lưu file, xóa backup cũ, gọi `engine.new()` dựng toàn bộ schema save (`extras`, `additions`, `v6`, `ascend/runes/onboard.normalise`, `kits.learn`) rồi ghi file. Phần này thuộc D (lưu trữ, tạo save, migration), chuyển cùng `engine.new/save/load/migrate` để không phải giữ hai bản schema.
- `onboard.normalise` chạy khi tạo và nạp save, thuộc D. `onboard.announce` đã chạy trong vòng boss Rust từ A3.
- `wheel.py` chỉ dựng hình vòng quay (`render`, `preview`, `target`, `ease`), không ghi save. Thuộc F. Lượt quay (`events.spin/spins`) đã chạy Rust từ mục 15.

**Kiểm chứng:**

- `cargo build/test/clippy --release --locked` cho core: pass, clippy không cảnh báo, thêm test Rust `python_truthiness`.
- `AFK_CORE={python,rust,verify} python3 -m unittest discover -s tests`: 329/329 pass ở cả ba, 0 skip.
- `tests/test_native_onboard.py` gồm 8 kịch bản: người chơi mới đi hết 7 bước có phím sai xen giữa, chờ đúng bước, bước cuối và log hoàn tất, save cũ thiếu `tutorial`, vượt số bước, đồ mặc trên tướng khác, bỏ dấu ✦ (trùng, không có, thiếu `fresh`). Mỗi bước so state, JSON và thông báo ở python/rust/verify. Ở rust mọi lệnh chạy qua Rust, không fallback. Thêm test: hướng dẫn xong thì không qua ABI, bước âm chạy Python, mod đổi chữ được dùng, mod đổi hàm kiểm tra chạy Python, verify bắt lệch cố ý.

**Số đo** (200 lượt, save mới mỗi lượt, median / p95 ms, có tính bridge):

| Action | Python | rust |
|---|---:|---:|
| `onboard.check` | 0,001 / 0,004 | 0,514 / 0,854 |
| `onboard.seen` | 0,001 / 0,003 | 0,478 / 0,787 |
| `endgame.act` bộ lọc | 0,001 / 0,003 | 0,601 / 1,167 |

Giống các mục trước: chậm hơn vì JSON hóa cả save hai chiều, mọi lệnh dưới 1,2 ms. `check` chỉ qua ABI trong 7 bước đầu của save mới.

**Đánh giá C:** mọi action ghi save trong `daily.py`, `events.py`, `endgame.py`, `journey.py`, `progress.py` (`play`, `act` chuyển tiếp) và `onboard.py` đã chạy Rust, có test đối chiếu riêng. Ô C để [x] khi người nhận việc chấp nhận việc chuyển `reset_save` sang D. Python vẫn khởi chạy, giữ save, vẽ giao diện và chạy các hàm chỉ đọc. Việc tiếp theo là D, bắt đầu từ `engine.new`, `save`, `load`, `migrate`.


## 18. Kết quả đợt D đầu tiên: schema save, file save, gói cloud (19/12/2026)

**File:** `core/src/actions/save.rs` (mới: `new_game`, `migrate`, `upgrade_v1/old/v7`, `top_up`, `normalise_talents/ascend/runes/onboard`, `discover_all`), `core/src/pyjson.rs` (mới: `dumps` như `json.dumps` kể cả `separators=(",", ":")`, `float_repr` như `repr(float)`, `loads` từ chối số nguyên ngoài i64/u64, NaN, Infinity), `core/src/store.rs` (mới: `save`, `load` kèm `party-vN.json`, `reset`, `pack`, `prepare_write`, `unpack`, `revisions`), `core/src/lib.rs` (`afk_store`), `core/src/actions.rs` (`mod save`, `schema_request`, `Reply::into_state`), `core/Cargo.toml` (`flate2`, `base64`), `afk_sh/engine.py` (`new`, `migrate`, `save`, `load` thành bộ chọn + `reference_new`, `reference_migrate`, `reference_save`, `reference_load`; `reset_save` gọi Rust ở `rust`), `afk_sh/cloud.py` (`pack`, `prepare_write`, `unpack` + `reference_*`), `afk_sh/native.py` (`store`, `save`, `load`, `reset`, `dumps`, `_jsonable`; `_action_mirrored` thêm các hàm schema), `tests/test_native_save.py` (mới).

**Cách chạy:** `new_game` nhận seed và stamp Python đã rút (`time.time()` rồi `random.randrange(2**32)` như cũ) nên luồng RNG không đổi. Khóa được chèn đúng thứ tự dict Python, nên JSON ghi ra giống từng byte. `save` ở `rust`: Python đổi tuple thành list như `json.dumps`, kiểm tra `plain`, Rust ghi `party.tmp` rồi đổi tên. `verify` so chuỗi JSON của Rust với `json.dumps` trước khi ghi. `load` ở `rust`: Rust đọc file, chép `party-vN.json` với save cũ (giữ mtime như `shutil.copy2`), migrate. `verify` chạy Rust ở chế độ `dry` (không chép backup) rồi chạy bản chuẩn và so. File hỏng, phiên bản lạ, save mod khác thì Rust trả NULL và Python báo đúng lỗi cũ. `cloud.pack/prepare_write/unpack` gọi Rust. `verify` so nội dung đã giải nén vì zlib của Python và `flate2` có thể cho byte khác nhau, và so khóa `added` theo tập hợp vì Python dùng `set`.

**Lỗi tìm thấy:** số thực dạng tie (ví dụ `0.0014200210571289062`) được `{:e}` của Rust làm tròn lên còn `repr` của Python làm tròn chẵn. `float_repr` lấy số chữ số ngắn nhất từ `{:e}` rồi định dạng lại bằng `{:.Ne}` (làm tròn chẵn). Kiểm 200.000 số thực ngẫu nhiên khớp `json.dumps`.

**Kiểm chứng:**

- `cargo build/test/clippy --release --locked` cho core: pass, clippy không cảnh báo. Thêm test Rust `python_float_repr`, `python_dumps`, `pack_round_trip`.
- `AFK_CORE={python,rust,verify} python3 -m unittest discover -s tests`: 343/343 pass ở python và rust. Ở verify, `test_release.test_cli` bắt được lỗi làm tròn ở trên, sau khi sửa pass. Một lượt `test_recovery.test_offline_last_close_and_resume` lỗi do thời gian (daemon asyncio), chạy lại 3 lần đều pass.
- `tests/test_native_save.py` (12 test): migrate save v1 (thêm dòng phụ bằng `Random(seed)`), v3 ở ải 100 và ải 40, v4 có `paths` trong preset, v5 khóa tướng và nhiệm vụ, v6 mở rộng 10 ô và `top_up`, v7 sang bộ kỹ năng, v8 thiếu trường (ngọc cũ thành rune, `reborn`, kit ngắn), v8 đã chơi chưa có `tutorial`, v8 nguyên vẹn. So state và byte JSON ở rust/verify, rust không fallback, migrate lần hai không đổi gì. Lỗi (mod khác, phiên bản 9, thiếu cấp) giống hệt Python. `new()` giống từng byte và rút RNG như cũ. Hàm schema bị thay thì Python chạy. Save/load/reset trên thư mục tạm: byte file giống nhau ở 3 backend, số 2^70 ghi qua Python, backup cũ được giữ, file hỏng báo `JSONDecodeError`, reset có và không `purge`.

**Còn lại của D:** khóa `party.lock`, daemon `shared.py` (socket, phiên dùng chung), lớp HTTP `cloud.Cloud` (Supabase RPC, outbox, checkpoint, `reconcile`), `realtime.py` (websocket), `mobile_pair.py`. Các phần này điều phối I/O quanh vòng chơi Python nên chuyển cùng CLI Rust ở E: `reconcile` cần `sync` hoàn chỉnh trong Rust (kể cả wave đầu dùng snapshot trận dở).

## 19. Kết quả tiếp theo: advance trọn vẹn, CLI Rust, view, WASM (19/12/2026)

**File mới:** `core/src/host.rs` (chạy game không cần Python: `Host::{new, seeded, load, save, new_game, migrate, advance, sync, action}`, `Clock`), `core/src/view.rs` (`engine.label`, `loot.details`, `engine.cp`/`team_cp`, `cli.status` và dòng chữ của nó, dòng tmux, `reports.summary/lines`, `encounter_duration`; ABI `afk_view`), `core/data/tables.json` + `tools/export_tables.py [--check]` (bảng dữ liệu nhúng vào binary, xuất từ Python, từ chối khi có `AFK_MOD`), `cli/` (crate `afk-cli`, binary `afk`), `mobile/src/core.js`, `tools/build_wasm.py`, `tools/wasm_replay.cjs`, `tests/test_native_view.py`, `tests/test_native_cli.py`, `tests/test_native_wasm.py`.

**File sửa:** `core/src/advance.rs` (`Loop::drive`; `Full` = toàn bộ `engine._advance` một lần gọi, kể cả trận đầu từ snapshot, quà boss vào túi và snapshot cuối; `local_date`, `iso_week`; ngày giờ trên WASM do host cấp), `core/src/drops.rs` (`afk_weekend` ngoài unix), `core/src/random.rs` (`getrandbits`, `below`, `sample` như CPython), `core/src/pyjson.rs` (`fmt_g`, `commas`, `commas_f`, `py_str`, `py_repr`), `core/src/party.rs` (`lineup`), `core/src/actions.rs` (action `challenge`), `core/src/lib.rs` (`afk_advance_full`, `afk_view`, `afk_alloc`, `afk_dealloc`, `afk_len`), `core/Cargo.toml` (`libc` chỉ trên unix), `afk_sh/engine.py` (`advance` thử `native.advance_full` trước ở rust/verify; `challenge` qua Rust), `afk_sh/native.py` (`advance_full`; snapshot JSON được dựng lại thành tuple `Unit`), `afk_sh/cli.py` (`AFK_NOW`, `AFK_SEED` cho test so sánh), `.github/workflows/test.yml`, `.gitignore`.

**CLI Rust:** cùng đối số, stdout, mã thoát, thông báo lỗi tiếng Việt và byte file save với `python3 -m afk_sh`. Lệnh chưa chuyển (giao diện tương tác, `bar`, `gallery`, `dots`, `cloud`, `expedition` không đối số, `-h`) và mọi lệnh khi có `AFK_MOD` sẽ gọi `python3 -m afk_sh` (`AFK_PYTHON` để chọn trình thông dịch); không có Python thì báo rõ. `AFK_NOW`/`AFK_SEED` cố định đồng hồ và luồng ngẫu nhiên ở cả hai bản.

**WASM:** `wasm32-unknown-unknown`, xuất cùng C ABI; JS ghi chuỗi UTF-8 vào `afk_alloc`, đọc kết quả bằng `afk_len`, giải phóng bằng `afk_free`. Rust panic = trap, `core.js` nạp lại module và trả `null` (người gọi dùng đường dự phòng). Chỉ có một import: `env.afk_host_local_day(t)`, trả ngày địa phương theo `Date` của JS để lịch (cuối tuần, nhiệm vụ ngày) khớp `date.fromtimestamp` của Python, kể cả giờ mùa hè. Hàm toán `f64` cho kết quả giống native trên mọi lời gọi đã ghi.

**Kiểm chứng:**

- `AFK_CORE={python,rust,verify} python3 -m unittest discover -s tests`: pass cả 3 backend. Lỗi tìm thấy ở verify: save mobile nạp từ JSON có snapshot là list, đường `advance_full` giữ list trong khi bản chuẩn dựng tuple `Unit`; đã sửa (`native.advance_full` chỉ giữ object cũ khi nó là tuple).
- `cargo test/clippy --release` cho `core` và `cli`: pass, không cảnh báo. Test Rust mới `python_formats` (bắt lỗi `-0` của `format(-0.4, ",.0f")`).
- `tests/test_native_view.py`: bảng nhúng khớp Python, `events.week` 120 tuần, nhãn và dòng phụ của mọi món đồ, status/tmux/dòng status, `reports.summary/lines` trên 6 save (mới, 30 phút, có đồ, cuối game có snapshot, boss + viễn chinh, hardcore ngã).
- `tests/test_native_cli.py`: 29 lệnh nối tiếp (đọc, nhận thưởng, mở rương, mặc đồ, nâng cấp, đột phá, boss, viễn chinh, lỗi đầu vào, hardcore) so stdout, mã thoát, stderr và byte save; backup/restore/reset; khóa phiên.
- `tests/test_native_wasm.py`: ghi mọi lời gọi ctypes của một lượt chơi (`afk_action` new_game/claim/open_boxes/equip_best/upgrade/challenge/salvage, `afk_advance_full`, `afk_fight`, `afk_unit`, `afk_store` pack/unpack, `afk_view`), chạy lại trên WASM bằng Node: giống từng byte, ở múi giờ máy và `Pacific/Auckland`.

**Lệnh build:**

```bash
cargo build --release --locked --manifest-path core/Cargo.toml
cargo build --release --locked --manifest-path cli/Cargo.toml     # cli/target/release/afk
python3 tools/export_tables.py --check
python3 tools/build_wasm.py                                       # cần rustup target wasm32-unknown-unknown
```

**Vẫn qua Python hoặc JS khi bàn giao:**

| Phần | Chạy bằng | Ghi chú |
|---|---|---|
| Giao diện terminal tương tác, `bar`, `gallery`, `dots`, `cloud *`, replay | Python (`afk_sh/ui.py` …) | CLI Rust gọi `python3 -m afk_sh` |
| Vẽ terminal | QuickJS trong `renderer/` | F chưa bắt đầu |
| Daemon phiên chung, Supabase, realtime, pairing | Python | D còn lại |
| View của bản web (`bridge.py`) | Rust qua WASM (mục 20) | `bridge.py` giữ làm bản chuẩn cho test |
| DOM, worker, IndexedDB, service worker, vẽ canvas web | JS | JS nối API trình duyệt, giữ lại |
| Mod (`AFK_MOD`) | Python | bảng nhúng là dữ liệu gốc |


## 20. Kết quả hoàn tất G: bản web chạy core Rust qua WASM (19/12/2026)

**File mới:** `core/src/mobile.rs` (`bridge.run`: sync theo giờ yêu cầu, lệnh, view, replay; `bridge.candidate`, `bridge.restore`; `bridge.battle` gồm `bramEffects` = `bram.enemy_effects`, `bram_casts`, sự kiện Iris, `party`, `variants`; `studio.outfit/costume`, `Practice.team`, `showcase.sprite_gear`, `hero_parts`, `engine.snapshot/away`), `core/src/actions/pages.rs` (`progress.rows` cho mọi trang của menu hoạt động và các trang `orders`, `legacy`, `loss`, `album`, `stage`, `book`; `events.rows`, `endgame.options` + `journey.options`, `daily.rows/details/task_rows`, `ascend.rows/detail`, `skill_rows/detail` + `kits.describe`, `dungeon_rows`, `rune_rows`, `apex`, thú, viễn chinh, tháp; `progress.ready`, `onboard.available`, `menu_of`, `endgame.party_info`, `forge.summary/options`), `tests/test_native_mobile.py`.

**File sửa:** `core/src/lib.rs` (ABI `afk_mobile`), `core/src/host.rs` (`Host::with_random`: WASM không có `/dev/urandom` và đồng hồ nên worker đưa seed; `keep_hidden` giữ `_when` đúng vị trí như dict Python; `Host::advance` thay cả save nên trường advance đã xóa như `next_stage` không còn sót — lỗi này chỉ lộ ra khi so save mobile), `core/src/party.rs` (`keep_rune_lists`: trong một lệnh web mọi unit dựng ra đều thêm `"runes": []` như Python; `View::overrides`, `synergy`, `blank` công khai), `core/src/skills.rs` (`active_of`), `core/src/actions.rs` (action `kit_auto`, `Request::game` cho view), `core/src/pyjson.rs` (`dumps_ascii` = `json.dumps` mặc định), `core/src/view.rs` (`report_lines`), `tools/export_tables.py` (bảng `pages`), `afk_sh/native.py` (`has_mobile`, `mobile`, `mobile_call`), `mobile/src/worker.js`, `mobile/build.py`, `mobile/package.json` + lock (bỏ `pyodide`).

**Cách chạy:** worker gửi `{save, request, now, random, seed, fresh}` vào `afk_mobile`. `random` là trạng thái MT19937 của luồng chung (624 từ + vị trí) mà lần gọi trước trả về; lần đầu worker đưa `seed` lấy từ `crypto.getRandomValues`. `fresh` là seed cho từng `random.Random()` mà lệnh tạo (boss ngày, hầm rune), cũng lấy từ crypto. Kết quả `{"out": {save, view, msg, away}, "random": …}`; lỗi Python (ví dụ rèn món không tồn tại) thành `{"out": {"error": tên}}` và worker báo lỗi như trước. Ngày giờ lấy từ `now` qua `afk_host_local_day`. Save trả về là `json.dumps(g)` đúng byte. `bridge.py` không còn được tải; nó giữ làm bản chuẩn cho test.

**Kiểm chứng:**

- `tests/test_native_mobile.py`: 5 save (mới, đầu game, giữa game, cuối game có rune/thú/trận thua, cuối game đang đánh boss và đang viễn chinh) × mọi trang (`progress.MENU`, home, bag, heroes, training, book, item, trang 2 của túi, mọi tướng ở kỹ năng và tủ đồ) ở 3 mốc giờ, (672 view) và chuỗi 98 lệnh mỗi save (490 lệnh) (nhận, mở rương, mặc đồ, nâng cấp, boss, đổi đội, rèn, kỹ năng, tủ đồ, luyện tập, Enter ở mọi trang, leo tháp/hầm). So save, view, thông báo, replay và trạng thái `random` sau lệnh với `bridge.run` chạy Python (giờ `time.time` và `datetime.now` cố định). `candidate`/`restore` so với bridge. Bản WASM chạy lại 199 lời gọi qua Node: giống từng byte với native.
- `cargo test`, `cargo clippy --all-targets -D warnings` cho `core`; `cargo build` cho `cli`.
- `AFK_CORE={python,rust,verify} python3 -m unittest discover -s tests`: 360/360 pass ở cả 3 backend, 0 skip.
- Bản build cục bộ (`python3 mobile/build.py --keep-engine --out <thư mục tạm>`, phục vụ bằng `http.server`): `node mobile/browser.cjs` (Chromium), `node mobile/browser.cjs webkit`, `node mobile/cloud.cjs` (Supabase giả lập bằng PGlite, ghép mã, 7 revision, xung đột) đều pass, gồm tải lại offline. Không tải `engine.zip` hay Pyodide.
- `mobile/world-test.cjs` dừng ở bước dựng đội hình giả: test lấy sự kiện Iris của trận thật (mục tiêu ô 4) rồi vẽ với 1 boss, `pos[4]` không tồn tại. `bridge.py` chạy Python cho đúng dữ liệu này (đã so), nên lỗi không do WASM; cần sửa test hoặc `game.js` riêng.

**Không chạy:** `npm --prefix mobile run build` vào `docs/play` (bản đang phát hành) và `dist/`. Khi phát hành, chạy lệnh này rồi xem diff: các file Pyodide cũ trong `docs/play` sẽ bị xóa.

## 21. Kết quả hoàn tất E và D: giao diện tương tác Rust, phiên chung, đóng gói (19/12/2026)

**File mới:** `cli/src/term/progress.rs` (mọi trang của menu hoạt động, hướng dẫn `?`, trang xóa save với `RESET_ARMED`, tủ đồ cổ điển), `cli/src/term/replay.rs` (`Replay`: phát lại, tua, tự leo tầng, bảng kết quả, `report`), `cli/src/term/studio.rs` (hộp thoại skin/thú/kỹ năng/nhánh/trùng sinh/giao diện, `Practice`, `Reveal` và biến hình, `acquired`, `loot_card`, `welcome`, `snapshot`), `cli/src/term/uikit.rs` (`buttons`, `pick`, `highlight`, `style`, `compact`), `tests/test_native_play.py`.

**File sửa:** `cli/src/ui.rs` viết lại thành bản port `ui.play` (thay vòng lặp rút gọn cũ), `cli/src/shared.rs` (`Session.frame` như `shared.Session.frame`: commit `pending` trước khi lấy state, `begin` ghi `pending`, `away` cho màn chào, đóng phiên gửi lần commit cuối), `cli/src/tty.rs` (`key` như `ui.key`: Esc, F5 qua `[15~`/`[[E`, chuột SGR thành `click:x:y`/`up`/`down`, `backtab`; bật/tắt `?1000h ?1006h`), `cli/src/main.rs` (`afk __script`, `local_clock`, `commas`), `cli/src/term/wheel.rs` (`render_with`), `cli/src/term/panels.rs` (`round(x, 2)` của tốc đánh làm tròn như Python), `core/src/mobile.rs` (`terminal_act`: `progress.act` không kiểm tra hàng như `ui.play`, không để `rows` ghi `tower_season` vào save; `terminal_spins`; `last` = `daily.LAST`; `practice_team/practice_fight`; trận gương mang `hp`, `enemy`, `reason`), `tests/test_native_ui.py` (`Helpers.test_ui_helpers`), `tests/test_native_client.py` (chờ đúng chữ của giao diện mới; HD cần theme màu như `ui.play`).

**Cách chạy:** trên unix `afk` mở daemon (`afk __shared`) rồi chạy `ui::play`: mỗi khung `frame("get")`, mỗi phím đổi state `frame("begin")` rồi sửa bản cục bộ, khung sau commit. Hoạt động gọi `Mobile::terminal_act` với luồng ngẫu nhiên của game (đổi chỗ `host.random`), mỗi `random.Random()` của Python (hầm rune, rune, rương boss ngày) lấy seed riêng từ entropy hệ điều hành, không rút từ luồng chính. `AFK_UI=python` vẫn mở giao diện Python.

**Kiểm chứng:**

- `tests/test_native_play.py` (13 test): `ui.play` của Python chạy trong tiến trình với bàn phím, `time.monotonic`, `time.time`, `datetime.now`, `date.today`, kích thước terminal và `random.Random()` giả; Rust chạy `afk __script` với `AFK_NOW`, `AFK_SEED`, `AFK_FRESH`. So mọi khung (chữ, màu, chọn) và save cuối. Kịch bản: điều hướng, mở rương, đồ cuối game, Enter ở mọi trang của menu (30 trang, xem replay), màn chiến đấu, leo tháp và hầm tự động, vòng quay, rương boss ngày, hộp thoại kỹ năng/tủ đồ/thú/luyện tập, rèn, bộ lọc, album/lưới, đổi đội, thẻ tướng, xóa save hai lần Enter, chuột và Tab, terminal hẹp, `--compact/--minimal/--ascii --theme nord/--no-animation`, màn chào sau 9 giờ offline. Lỗi tìm thấy và đã sửa: hằng `BATTLES` thiếu trong `term.json` (Enter đôi trong replay), `_when` còn trong save cục bộ sau khi lưu, thời điểm `now`/`time.monotonic()` khác nhau trong xử lý phím, `rows` của tháp ghi `tower_season`, trận gương thiếu tổng HP, `round(2.275, 2)`.
- `Helpers.test_ui_helpers`: `buttons`, `pick`, `highlight`, `style` trên mọi trang của 2 save, 11.954 phép so.
- Chạy thật trong PTY với `AFK_HOME` tạm: daemon mở, sửa state được lưu (`auto` đổi), F5 báo `Đã lưu`, thoát sạch, không còn tiến trình `__shared`. `tests/test_native_client.py` (unix socket và TCP, HD có `afk-render`) pass.
- `AFK_CORE={python,rust,verify} python3 -m unittest discover -s tests` (AFK_HOME tạm): 401/401 pass ở cả 3 backend, 0 skip.
- `cargo clippy --all-targets -D warnings` cho `core`, `cli`, `renderer`: không cảnh báo; CI giờ lint cả `cli --all-targets` và `renderer`. `cargo test` cho `cli`, `renderer` pass.
- `tools/check_wheel.py` (trong venv tạm có `build`): wheel portable và wheel native `macosx_15_0_arm64` cài sạch, nâng cấp, chạy khi không có Python, save giữ nguyên byte.

**Vẫn qua Python hoặc JS:**

| Phần | Chạy bằng | Ghi chú |
|---|---|---|
| Mod (`AFK_MOD`) | Python | bảng nhúng trong binary là dữ liệu gốc |
| Giao diện tương tác trên Windows | Python | `ui.rs`, `tty.rs`, daemon dùng API unix |
| `AFK_UI=python`, `AFK_CORE=python` | Python | đường quay lại có chủ đích |
| Mã vẽ dùng chung với web | JS là nguồn, terminal chạy bản dịch Rust | sửa JS rồi chạy `node tools/export_art.cjs` |
| DOM, worker, IndexedDB, service worker, canvas web | JS | như mục 20 |

**Không chạy:** build vào `docs/play` hay `dist/`, kết nối Supabase thật, sửa save thật. Không tag hay phát hành bản mới.

**Kế hoạch trước mục 22 (H):** phát hành tag mới rồi cập nhật `Formula/afk.rb` stable sang tarball có crate Rust; build wheel native cho Linux trong CI phát hành; quyết định có giữ Python cho Windows và mod không, rồi mới gỡ runtime Python.

## 22. Đóng gói và đối chiếu bản cài cục bộ ngày 19/12/2026

### Chạy và quay lại

- `./afk` chạy thẳng binary release trên Unix, kể cả với PATH trống. `python3 afk` và `AFK_CORE=python ./afk` vẫn hoạt động. Bản cài độc lập chỉ cần đặt `afk` và `afk-render` cạnh nhau. Dùng bản portable hoặc checkout có Python khi cần mod, QR tùy chọn hoặc đối chiếu. Mã ghép điện thoại chạy trực tiếp trong Rust.
- `setup.py` đóng gói CLI, renderer và thư viện core cho Linux/macOS. Wheel Windows dùng `afk_core.dll`, `afk-render.exe` và CLI Python. `core/src/advance.rs` dùng `localtime_s` cho ngày địa phương trên Windows. `afk_sh/dots.py` nhận đúng tên file theo nền tảng.
- `tools/check_wheel.py` cài portable, tạo save, chuyển sang native, nạp thư viện thật, so status và byte save, cài native trong venv sạch thứ hai rồi hạ bản cài đầu về portable. macOS arm64 pass, không còn binary sót sau khi hạ. Gói đã thử ở `dist/rust-local/`. Không dùng dữ liệu người chơi.
- `tools/stage_native.py` tạo tar chứa đúng hai binary, giải nén vào thư mục tạm và chạy với PATH trống. Tùy chọn `--web` build WASM và ZIP riêng. SHA256SUMS của tar và ZIP đều khớp. Không ghi vào `docs/play`. Lệnh bên dưới cần thư mục đích mới và môi trường Python có build, setuptools, wheel.

```sh
for crate in core cli renderer; do
  cargo build --locked --release --manifest-path "$crate/Cargo.toml"
  cargo test --locked --release --manifest-path "$crate/Cargo.toml"
  cargo clippy --locked --release --all-targets --manifest-path "$crate/Cargo.toml" -- -D warnings
done
python3 tools/check_wheel.py --out dist/tested-wheels
python3 tools/stage_native.py --out dist/standalone --web
python3 tools/compare_renderer.py
```

### Kết quả

- Rust release trên macOS arm64, rustc 1.100.1 và Python 3.14.7. Core 24 test, CLI 1 test, renderer 4 test, không bỏ qua. Clippy qua cả ba crate. `tools/bench_core.py -n 5200 --verify-only` khớp 342.111 frame.
- `tools/compare_renderer.py <binary QuickJS tham chiếu>` khớp byte PNG ở 536 khung. `tests/render_frames.sha256` lấy từ chính bản QuickJS đó. Chạy lại không cần đối số, khớp 536/536. Bỏ khung đầu, trung vị 26,20 ms, p95 51,82 ms, trung bình 35,17 FPS, RSS cuối 60.960 KiB. Đo cả đường stdin/stdout khi máy còn chạy test khác.
- `tests/test_native_cli.py` kiểm tra launcher với PATH trống và gallery khi tiến trình đọc đóng pipe sớm. `cli/src/main.rs` không còn panic ở trường hợp đó.
- `mobile/browser.cjs` tái hiện bấm nâng cấp trong lúc worker đang làm mới. `mobile/src/game.js` chờ vẽ xong rồi thực hiện một lần, bỏ thao tác nếu revision thay đổi hoặc có lỗi. Chromium và WebKit qua 18 skin và tải lại offline. PGlite giả lập cloud qua 7 revision và xử lý xung đột. `mobile/world-test.cjs` qua 10 thế giới, fixture đã bỏ sự kiện trận cũ khi thay đội hình.
- `cargo check --target x86_64-unknown-linux-gnu` qua core, renderer, CLI. `cargo check --target x86_64-pc-windows-msvc` qua core và renderer. Chưa chạy ứng dụng trên hai hệ điều hành này. Workflow test chạy cài sạch và nâng cấp wheel trên ba nền tảng với Python 3.14.
- Tại thời điểm mục 22, H chờ kết quả cài và chạy trên runner Linux/Windows. Mục 23 đã xác nhận. Bản stable v1.6.0 chưa chứa crate Rust. Chỉ đổi URL, SHA và phụ thuộc Homebrew stable khi có tarball mới. Giữ đường rollback cho mod và Windows. Không publish, kết nối cloud thật hoặc thay phiên đang chơi trong lần kiểm tra này.


## 23. Hoàn tất kiểm tra H ngày 19/12/2026

[GitHub Actions 50506096580](https://github.com/dungntk309/afk.sh/actions/runs/50506096580) trên nhánh tạm `ci/rust-handoff-20261219`, commit `385185a`, qua cả 6 job. Mỗi ô ghi số test đạt / bỏ qua trên 401 test Python. Không có lỗi. Python 3.11 chạy portable. Python 3.14 build native và chạy verify. Ubuntu 3.14 build thêm WASM.

| Runner | 3.11 | 3.14 | Wheel native đã thử |
|---|---|---|---|
| Ubuntu | 265 / 136 | 401 / 0 | linux_x86_64 |
| macOS | 265 / 136 | 398 / 3 | macosx_11_0_arm64 |
| Windows | 261 / 140 | 351 / 50 | win_amd64 |

- `tools/check_wheel.py` dựng sdist từ cây nguồn tạm, giải nén, build hai wheel rồi thử cài sạch, portable → native → portable ngoài repo. Kiểm tra thư viện, status, byte save và PNG 640×640 với PATH trống. `setup.py` sửa nhãn universal2 do Python trên runner macOS trả về khi Cargo chỉ build cho máy chủ. Đối chiếu kiến trúc cả ba file bằng lipo.
- `.github/workflows/test.yml` build và test renderer cả trên Windows. `tests/test_input.py` giả lập API blocking kể cả khi Python thiếu hàm. `tests/test_native_advance.py` dùng mốc nửa đêm địa phương khi thiếu tzset. Hai lỗi Windows ở lượt đầu đã hết.
- `core/src/advance.rs`, `core/src/drops.rs`, `cli/src/main.rs`, `cli/src/cloud.rs` suy ra kiểu thời gian từ API hệ điều hành để tránh cảnh báo trên musl. Dùng chung local_day cho cuối tuần và kiểm tra tràn khi chuyển giây.
- Alpine Linux ARM64 trong Docker, Python 3.14.11, Cargo 1.100.1. Wheel, rollback và SHA256 tar độc lập đạt. Cargo test release 24 core, 1 CLI, 4 renderer. test_release 8, test_update 7, test_native_renderer 3, không bỏ qua.
- macOS ARM64 cục bộ, `AFK_CORE=verify python3 -m unittest discover -s tests` đạt 401/401. `python3 tools/bench_core.py -n 5200 --verify-only` khớp 342.111 frame. `tools/stage_native.py --web` tạo tar và ZIP ở thư mục tạm, cả hai qua kiểm tra SHA256. Chạy lại check_wheel với `_PYTHON_HOST_PLATFORM=macosx-15.0-universal2` ra đúng wheel arm64.

**Phạm vi**. Windows dùng CLI Python với core và renderer Rust. Mod và chế độ đối chiếu vẫn dùng Python. Web dùng WASM cho core và JS cho canvas, DOM, worker, IndexedDB, service worker và mạng. Chưa merge hoặc phát hành. Homebrew stable giữ v1.6.0 đến khi có tarball mới chứa Rust để xác minh SHA256 và chuyển phụ thuộc build. Không đổi docs/play hay save người chơi.

## 24. Bản Rust chạy độc lập trên Unix, Windows và trình duyệt

- `afk` xử lý symlink trước khi tìm binary. Bản native đọc mod bằng `cli/src/mods.rs`. Đường dẫn mặc định là `~/.afk-sh/mods/<12 ký tự SHA-256>`. Các tướng thêm mới kế thừa bộ kỹ năng và hoạt ảnh. Cloud chỉ áp dụng cho đội thường.
- Windows dùng `windows_console.rs`, khóa tệp, bộ sinh số ngẫu nhiên hệ điều hành và daemon TCP trên loopback. Gói native thêm `afk.exe`. Đã kiểm tra biên dịch chéo bằng cargo check. Cần chạy trực tiếp trên Windows để xác nhận thao tác console.
- Lõi và renderer build thành hai module WASM. Các phần timeline, HUD, màn hình, đồ họa và quyết định xử lý xung đột chạy trong Rust. JavaScript xử lý tương tác trình duyệt, điều hướng, hàng đợi worker, IndexedDB, ghép máy, HTTP, Canvas và service worker.
- `cargo run --release --locked --manifest-path cli/Cargo.toml --example build_web -- dist/web` tạo thư mục website mới. Xem `docs/mobile-vi.md` để chạy kiểm thử. Sau khi sửa nguồn art, chạy công cụ xuất tương ứng trước khi build lại. Quái gốc 0–2 dùng atlas lấy mẫu 512 mốc mỗi chu kỳ từ `tools/export_classic.cjs`.
- Python vẫn dùng cho bộ tham chiếu, kiểm thử, công cụ và gói portable. Homebrew stable v1.6.0 và nội dung đang phục vụ tại GitHub Pages chưa đổi.
