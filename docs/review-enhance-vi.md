# AFK.sh · Review trải nghiệm và kế hoạch nâng cấp

16/12/2026 · Các mục đánh giá bên dưới mô tả bản trước nâng cấp. Xem [hướng dẫn chơi hiện tại](guide-vi.md) để tra phím và luật mới.

## Kết quả sau nâng cấp

Chạy `python3 -m tools.check_progression` để kiểm tra lại. Với đội khởi đầu trong mô phỏng, 326/768 tổ hợp thắng ở Thường và 123/768 ở Khó, trong đó có 47 đường hiểm thắng ở Khó. Đây là số tổ hợp thắng, không phải tỷ lệ thắng của người chơi.

Trên máy thử, với 2.000 món cùng ô, lần tính đầu cho bảng tổng quan mất khoảng 27 ms, lần dùng lại khoảng 0,12 ms. Mô phỏng 12 giờ AFK mất khoảng 1,5–1,8 giây. Các số đo này không bao gồm thời gian vẽ terminal. Cần thêm phản hồi người chơi để đánh giá độ khó.

**Ưu tiên đầu tiên là để người chơi thấy đội của mình chiến đấu, hiểu kết quả và biết nên đổi gì ở lượt sau.** Giữ trận AFK chạy nền và chế độ một dòng. Dùng Tháp tầng 1–5 để kiểm chứng toàn bộ luồng trước khi mở rộng sang các hoạt động khác.

## 1. Hiện tại chơi thế nào?

Từ màn chính bấm M, dùng ← → đổi nhóm, ↑ ↓ chọn dòng, Enter mở. Cửa sổ hẹp hiển thị một danh sách. M mở lại danh mục từ đầu, Esc trong các trang này về trận AFK.

| Tính năng | Thao tác và tác dụng hiện tại | Điều dễ hiểu nhầm |
|---|---|---|
| Tháp vô tận · Thử thách | Enter thách đấu boss tầng hiện tại. Thắng lên tầng và nhận 3 bụi. Mỗi tầng chia hết cho 5 thêm 1 rương Cổ. Thua giữ tầng, thử lại được. | Chỉ thấy dòng kết quả ngắn và số tầng mới. Hiệu ứng trên màn hình sau khi thắng đã là của tầng kế tiếp. |
| Di tích cổ · Thử thách | Enter bắt đầu. Chọn một trong ba tăng cường rồi Enter **đánh ngay**. Lặp lại 5 phòng, phòng cuối là boss. Thắng cả lượt nhận 1 rương Thiên. Thua mất các tăng cường của lượt. | Không có bước xác nhận riêng. Con trỏ về ATK sau mỗi phòng. Không thấy các hiệu ứng đã tích hay địch sắp gặp. |
| Kho báu · Đồ & thông tin | Enter “Thử sức” đánh quái theo kỷ lục ải, tối thiểu ải 1. Thắng nhận 5 rương Vàng vào I, tối đa một lần mỗi ngày. Thua được thử lại. | Tên và vị trí gợi ý đây là kho chứa đồ. Sau khi nhận vẫn hiện “Thử sức”. |
| Album · Đồ & thông tin | Tự cộng chỉ số toàn đội khi đạt 25/50/100% từng nhóm. Đếm tổ hợp ô × phẩm, loài đã hạ 500 con, kỷ lục ải, thú và skin. | Các mốc thay thế nhau. Ví dụ 15/60 tổ hợp cho +2% ATK, 30/60 thành +4%. Chưa có danh sách phần còn thiếu. |
| Bộ sưu tập · Đồ & thông tin | Ghi nhận vũ khí chính, giáp, nhẫn của từng tướng, tổng 30 món ở bộ dữ liệu hiện tại. Mỗi 3 món khác nhau bất kỳ tăng 2% vàng, không cần mặc hay đủ bộ cùng tướng. | Cùng một món có thể tính cho cả hai hệ. Đổi phẩm cùng món có thể thêm tiến độ Album, số món riêng vẫn giữ nguyên. |

Sổ quái còn có mốc 100 con mỗi vùng cho +1% EXP. Hiển thị chung cả mốc 100 và 500 để giải thích vì sao EXP đã tăng mà Album vẫn 0/10.

## 2. Những gì đã kiểm chứng

Chạy 79 test bằng `python3 -m unittest discover -s tests` với AFK_HOME tách biệt, tất cả đều qua. Tạo hồ sơ mới, gọi trực tiếp hàm xử lý hoạt động và dựng màn hình chữ ở 40×5, 80×13, 96×24. Đọc đường đi của phím trong UI. Chưa chơi xuyên suốt trong terminal tương tác, chưa kiểm chuột, màu, tốc độ hiển thị thực hay đo với người chơi. Các con số cân bằng bên dưới là mẫu thử hoặc mục tiêu đề xuất.

| ID | Cách tái hiện và quan sát | Cần sửa và tiêu chí nghiệm thu |
|---|---|---|
| UX01 | Tháp và Di tích gọi `arena.fight` nhưng chỉ trả chuỗi. UI hiện thông báo 3 giây nếu còn chỗ. Trong mẫu thử Tháp thua liên tiếp hai lần cùng tầng, boss còn đúng 11 HP. | Phát lại dữ liệu trận, giữ báo cáo tới khi người chơi rời đi. Nêu rõ khi cùng đội và điều kiện sẽ cho cùng kết quả. |
| UX02 | Mở Album, Bộ sưu tập, Sổ quái hoặc Thống kê rồi Enter. Thanh phím gợi ý Enter nhưng xử lý trả chuỗi rỗng. | Chỉ hiện phím có tác dụng. Enter mở chi tiết khi có, trang chỉ đọc phải ghi rõ. |
| UI03 | 80×13, menu M sinh 14 dòng, UI cắt dòng hướng dẫn cuối. 40×5, dòng Album dài tới 63 ký tự, mô tả Di tích dừng giữa câu. 80×13, Bộ sưu tập và Kỹ năng mất phần giải thích. | Dành chỗ cố định cho hành động, thu ngắn hàng và phân trang chi tiết. Kiểm tra cả số dòng và độ rộng hiển thị sau khi xử lý ký tự. |
| BUG04 | Bộ sưu tập ghi mở tướng ở ải 5/15/30/50. Hồ sơ mới có Bram và Iris. Nhiệm vụ đầu mở Sora sau 300 quái. README nói 8 tướng, dữ liệu có 10. Hướng dẫn H → D còn cả bản 3 ô và 10 ô. | Lấy nguồn mở từ nhiệm vụ và vòng quay. Đồng bộ README, hướng dẫn, trợ giúp và tên phím với dữ liệu hiện hành. |
| BUG05 | Boss ngày chưa đánh, chọn dòng tầng 3 đang khóa rồi Enter. Hàm xử lý vẫn đánh tầng 1 và phát thưởng nếu thắng. | Chỉ cho đánh tầng đang mở. Dòng khóa nói rõ cần qua tầng nào, không đổi tiến độ. Phím đánh tiếp ở màn thưởng phải chỉ đúng tầng tiếp theo. |
| BUG06 | Kho báu thắng rồi mở lại, vẫn mời đánh. Bấm lần nữa mới báo đã nhận. Không thấy cộng trùng trong mẫu thử. | Hiện “Đã nhận hôm nay · I mở kho”, bỏ dấu sẵn sàng, sang ngày mới cho đánh lại. Áp dụng tương tự cho boss tuần. |
| UX07 | Tạo vũ khí chính Thường đã ghi Album, ép tỉ lệ thăng thành công 100% trong dữ liệu thử rồi thăng lên Tốt qua `forge.apply`. Sau `e.changed`, Album vẫn chỉ có mã 0, thiếu mã 1. | Quy tắc “từng nhặt” chưa rõ có tính thăng phẩm. Đề xuất tính mọi phẩm từng sở hữu, cập nhật ngay khi thành công, giữ mốc cũ và không đếm trùng. Bổ sung từ túi và đồ đang mặc với save cũ, không đoán món đã bán. |
| BAL08 | Hồ sơ mới, giữ nguyên đội, bắt đầu rồi chọn ATK cả 5 phòng. Làm 3 lượt liên tiếp nhận 3 rương Thiên cấp 1. | Rủi ro mất động lực đổi chiến thuật. Đo giá trị đồ thực nhận theo cấp và thời gian trước khi giới hạn thưởng. So sánh Boss Rush cũng có thể lặp. |

**Điểm cần rà thêm** khi bật tự đổi đội, tiêu đề dùng lực chiến đội hiện tại, trong khi Tháp có thể dùng đội lưu Tháp, Di tích và Kho báu dùng đội Boss. Hiển thị đúng tên đội thực chiến và lý do dùng đội dự phòng khi tướng đang viễn chinh. “Câm lặng −20% hồi chiêu” dễ bị hiểu thành có lợi. Công thức trừ 20 điểm giảm hồi chiêu, hãy ghi rõ tác động bằng thời gian của một chiêu trước và sau.

### Đối chiếu mã

- [Menu, mô tả, thao tác Tháp và Boss ngày](../afk_sh/progress.py) · [phím, cắt dòng, thời hạn thông báo](../afk_sh/ui.py)
- [Di tích, Kho báu và các thử thách phụ](../afk_sh/endgame.py) · [Boss ngày](../afk_sh/daily.py) · [nhiệm vụ và tướng](../afk_sh/events.py)
- [Mô phỏng và frames](../afk_sh/arena.py) · [cảnh chiến đấu](../afk_sh/battle_view.py) · [đội lưu, discover và thưởng](../afk_sh/engine.py) · [mốc Album](../afk_sh/talents.py) · [thăng phẩm](../afk_sh/forge.py)

## 3. Thiết kế UI và hành trình người chơi

**Màn chính.** Giữ cảnh chiến đấu, HP và dòng “Nên làm” hiện có. Ưu tiên một việc theo trạng thái. Lần đầu hiện “I mở kho → 3 mở hết → E tự mặc”. Sau đó cho thấy thay đổi lực chiến và tiến độ “Mở Sora · 84/300 quái”. Khi thua boss, ưu tiên xem lý do và chỉnh đội. Khi quay lại sau AFK, gom thu nhập, rương và mốc vừa mở vào một bản tóm tắt. Vẫn cho bỏ qua và dùng V.

**Menu M.** Hiện có 28 mục thuộc 4 nhóm. Giữ điều hướng bằng phím. Dòng đang chọn luôn có mô tả một câu, tiến độ và hành động cụ thể. Tách dấu “có quà” khỏi “còn lượt”, dùng chữ thay màu trong chế độ ASCII. Esc lùi một cấp và nhớ dòng vừa chọn. Mở từ phím tắt thì trở về nơi gọi. Hạn chế thay đổi phím quen thuộc.

| Nhóm đề xuất | Nội dung |
|---|---|
| Phiêu lưu | Chọn ải, Trận thua, Tháp, Di tích, Boss Rush, Đấu gương, Độ khó |
| Hôm nay | Boss ngày, Săn kho báu, Boss tuần kèm ngày đặt lại, Viễn chinh, Nhiệm vụ, Vòng quay |
| Đội hình | Kỹ năng, Rèn đồ, Giả kim, Thú, Đội lưu, Lọc đồ, Chuyển sinh |
| Sổ tay & đổi thưởng | Sưu tập, Sổ quái, Danh hiệu, Thành tựu, Thống kê, Tủ đồ, Cửa hàng xu |

**Một cửa Sưu tập, hai tab.** “Mốc toàn đội” giữ Album. “Đồ đặc trưng” giữ Bộ sưu tập. Không gộp công thức hay xóa dữ liệu. Dòng chọn hiển thị thưởng đang hưởng, phần còn thiếu và nơi kiếm. Ví dụ “14/60 · còn 1 để +2% ATK · thiếu Giáp Hiếm · xem nguồn”. Với đồ đặc trưng, dẫn đến rèn đúng tướng và ô nếu khả dụng, chỉ xem trước chi phí, không tự tiêu bụi. Với tướng khóa, dẫn tới điều kiện mở. Khi nhặt món mới, hiện một dòng ghi cả hai thay đổi nếu có.

**Kho và đội hình.** Phân biệt rương chờ nhận C với rương đã vào I. Sau khi mở, hiện số đồ tăng sức mạnh, số tự phân giải và bụi nhận. Trước khi tự mặc cho xem thay đổi theo mục tiêu đang chơi. Từ báo cáo thua đi thẳng tới tướng cần chỉnh, giữ vị trí khi quay lại. Kỹ năng chia chủ động và nội tại, ghim chi phí và tác dụng ở cấp kế. Nêu rõ khi tự cộng đang bật.

### Mẫu màn hình đề xuất

Các số dưới đây dùng để minh họa bố cục.

```text
THÁP VÔ TẬN     Tầng 4      Còn 2 trận thắng để lấy rương Cổ
Đội Tháp        Bram · Iris · Sora          [Đổi đội]
Sương mù        Đội mất 15% tốc đánh        Thắng +3 bụi
Boss            Xem đặc tính và kỹ năng nguy hiểm
[Enter] Đánh    [Esc] Trở về

THẤT BẠI        Tầng 4 · Hết HP · Boss còn 11 HP
Bram gục đầu tiên ở giây 6,2. Iris nhận đòn kế tiếp.
Thử tăng HP cho Bram để bảo vệ hàng sau lâu hơn.
[Chỉnh đội]     [Đánh lại]     [Xem lại]     [Trở về]
```

```text
DI TÍCH CỔ      ✓ — ✓ — [3] — 4 — Boss      Rương Thiên
Đã chọn         ATK ×1,30 · HP ×1,35
Phòng 3         Bầy quái · Chọn một hiệu ứng rồi giao chiến
> Sức mạnh      ATK ×1,30 → ×1,69
  Sinh lực      HP  ×1,35 → ×1,82
  Tốc độ        Tốc đánh +20%
[↑↓] Chọn       [Enter] Chọn và đánh        [Esc] Để sau
```

Ở 40×5 dành lần lượt một dòng cho tên và tiến độ, địch, lựa chọn, tác dụng hoặc kết quả, phím. Đưa thông tin phụ sang trang chi tiết. Ở 80×13 dùng danh sách cuộn khi lưới không đủ chỗ. 96×24 hiển thị đầy đủ đội, hiệu ứng và diễn biến.

## 4. Chiến đấu và chiều sâu

**Luồng chung** — xem địch và đội → quyết định → xem đánh → xem kết quả → đi tiếp hoặc chỉnh đội. Trận đầu phát tự động. Cho tua nhanh, bỏ qua và xem lại. Chế độ tắt hoạt ảnh đi thẳng đến báo cáo. Rương và bụi đã cộng phải ghi rõ nơi sử dụng. Giữ tính chất idle, không buộc bấm theo nhịp.

- Tách kết quả có cấu trúc khỏi chuỗi thông báo. Dùng chính frames từ một lần mô phỏng, lưu tạm đội, tầng, hiệu ứng, sát thương, thời điểm gục và thưởng. Tách phần vẽ cảnh khỏi trạng thái chiến dịch. Tháp trên 100 cần ánh xạ vùng hợp lệ cho hình ảnh, giữ nguyên cấp mô phỏng.
- Ghi tiến độ và thưởng đúng một lần trước khi phát lại. Không sửa frames dùng chung trong bộ nhớ đệm. Không dùng đồng hồ chiến dịch làm đồng hồ phát lại. AFK tiếp tục đồng bộ. Bỏ qua, Esc, giữ Enter, đổi kích thước, thoát rồi tải lại không được nhân thưởng hoặc tự chọn phòng mới.
- Tháp, Di tích, Kho báu, Boss ngày và tuần có thể dùng chung luồng. Boss Rush cần giữ chuỗi trận và cho tua tới trận thua. Đấu gương hiện chỉ trả thắng/thua, cần ghi diễn biến riêng. Ưu tiên báo cáo ngắn trước.
- Gợi ý sau thua phải dựa vào trận vừa đánh. Hết giờ mà đội còn khỏe thì chỉ mục tiêu tăng sát thương. Nếu tuyến trước chết sớm thì gợi ý phòng thủ. Chỉ gợi ý đồ, tướng hoặc kỹ năng người chơi có thể dùng. Không ghi đè báo cáo thua chiến dịch.

### Nội dung thử nghiệm sau khi luồng chung ổn định

| Chế độ | Quyết định đáng chơi | Phạm vi thử đầu |
|---|---|---|
| Tháp | Đọc quy luật tầng, đổi đội hoặc kỹ năng để vượt mốc. Hiện nay ba hiệu ứng xoay vòng và tầng nào cũng đánh boss. | 10 tầng, hai cụm 5 tầng. Cụm đầu dạy sống sót qua đòn mạnh, cụm sau dạy dồn sát thương đúng lúc. Tầng 5 và 10 có đòn báo trước, thưởng mốc và tên riêng. Cho xem lại tầng đã qua để thử đội, không phát lại thưởng. |
| Di tích | Chọn đường theo rủi ro và xây bộ hiệu ứng trong lượt. | Giữ 5 phòng. Phòng 1 học chọn buff, 2 chọn đường an toàn hoặc tinh anh, 3 chọn hiệu ứng bổ trợ, 4 thử khắc chế, 5 boss. Ví dụ nhánh khiên đổi phần khiên còn lại thành sát thương, nhánh tốc đánh kích hoạt hồi phục sau số đòn nhất định. |
| Săn kho báu | Cung cấp nguồn đồ ngắn hằng ngày, dễ nhận biết. | Giữ 5 rương Vàng và một lần thắng mỗi ngày. Sau khi đã thắng lần đầu, cho chọn đánh nhanh. Đo nhu cầu trước khi thêm loại thưởng. |
| Chiến dịch và cuối game | Dùng kiến thức từ boss để chọn kỹ năng, thú và đội lưu. | Thêm một đoạn truyện ngắn khi vào vùng, ghi đặc tính boss đã gặp vào Sổ quái, cho xem trước tác dụng chuyển sinh và những gì giữ lại. Thử một thử thách tuần dùng lại cơ chế đã học. |

Hiện mỗi phòng Di tích tạo lại đội. Nếu thêm phòng hồi máu phải có quy tắc giữ HP qua phòng trước. Bản thử đầu chỉ giữ hiệu ứng. Tránh thêm tiền tệ mới. So sánh các hướng chơi ở cùng mức trang bị và dùng ít nhất hai cách thắng khả thi cho mỗi boss mốc. Đo rương, bụi, giá trị đồ và số thao tác mỗi lượt ở đầu, giữa và cuối game trước khi đổi phần thưởng lặp lại.

## 5. Thứ tự triển khai và nghiệm thu

| Đợt | Việc giao được | Điều kiện hoàn tất |
|---|---|---|
| P0 · Sửa lỗi và chỉ dẫn | UI03, BUG04–06, UX02, làm rõ hiệu ứng, đánh dấu đã nhận, đổi tên Kho báu, ghi “Chọn và đánh”, giữ kết quả gần nhất. Chốt quy tắc UX07. | Các ca tái hiện ở mục 2 có test. Không còn phím giả hoặc mất hành động chính ở ba cỡ màn hình. |
| P1 · Tháp 1–5 | Dùng trận thật để phát lại, hiển thị đội và địch, báo cáo thắng/thua, chỉnh đội rồi trở lại. | Xem được đòn đánh và HP đổi. Tầng 5 cộng đúng 3 bụi và 1 rương Cổ. Thua giữ tầng. Kiểm tra thêm 100 → 101. |
| P1 · Di tích và Kho báu | Dùng lại phần phát trận của Tháp. Hiển thị đường đi, hiệu ứng tích lũy, phần thưởng và trạng thái ngày. | Rời giữa phòng rồi tải lại giữ đúng tiến độ đã hoàn tất. Thua xóa buff. Phòng 5 cho đúng một rương. Kho báu mở lại đúng ngày. |
| P1 · Điều hướng và Sưu tập | Menu theo mục tiêu, ghi nhớ vị trí, hai tab, liên kết tới nguồn đồ, đồng bộ mô tả và dữ liệu. Có thể làm song song với phần phát trận. | Người mới tự tìm nguồn món thiếu, phân biệt hai loại thưởng. Kiểm tra 14→15, 29→30, 59→60, đồ trùng, đồ thăng phẩm và save cũ. |
| P2 · Mở rộng | Boss ngày, tuần, Rush, Đấu gương. Thử 10 tầng và 5 phòng mới, chỉnh cân bằng BAL08. | Có so sánh trước/sau về lựa chọn, thời gian, nguồn thưởng. Giữ được cách chơi nhanh và AFK. |

**Cách đánh giá đề xuất.** Mời 5 người chưa chơi, không hướng dẫn miệng. Ít nhất 4/5 tự vào được trận Tháp trong 60 giây, qua phòng đầu Di tích và nói được buff đang có, tìm đúng 5 rương sau Kho báu, giải thích được khác biệt giữa hai tab. Sau một lần thua, hỏi họ sẽ đổi gì và vì sao. Ghi lại chỗ dừng, phím bấm nhầm và số lần phải mở trợ giúp. Đây là mục tiêu thử nghiệm, chưa phải kết quả đo.

**Kiểm thử hồi quy.** Chạy lại toàn bộ suite, bổ sung test chuỗi phím thật qua terminal giả lập, ảnh chụp dạng chữ ở ba kích thước trên, ASCII, không hoạt ảnh, chế độ một dòng, đội thiếu người, đội lưu bận viễn chinh, đổi ngày/tuần, lưu và tải giữa lượt. Đối chiếu kết quả xem đầy đủ với bỏ qua trên cùng đầu vào, gồm cả tiến độ AFK nền. Không phát hành thay đổi cân bằng cùng đợt sửa hiển thị để còn đo được tác động riêng.
