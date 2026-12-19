# AFK.sh · Idle RPG

Chạy `afk` trong Terminal hoặc `./afk` tại thư mục này. Trên macOS và Linux, build CLI bằng `cargo build --release --locked --manifest-path cli/Cargo.toml`. Bản Rust chơi offline không cần Python. Trong checkout, chạy `AFK_CORE=python ./afk` để quay lại bản Python 3.11+. Dùng bộ gõ ABC nếu phím tắt bị bộ gõ tiếng Việt giữ lại.

## Những phím mới trong 1.6.0

**Thử ngay** bằng `./afk --effects ultra` ở 112×34. Nhấn **Y** ở trận chính để đổi mức và lưu lựa chọn. Low giản lược cảnh và hiệu ứng, Normal giữ hiệu ứng chiêu, Ultra thêm hạt chuyển động từng vùng. `--no-animation` tắt chuyển động và đưa thử thách tới kết quả.

| Màn hình | Thao tác |
|---|---|
| Kỹ năng **K** | **P** xem chiêu và cấp tiếp theo. **1–4** mở từng nhánh, **← →** xem các lựa chọn, **Enter** chốt, **Esc** hủy. Chọn lần đầu miễn phí. Đổi nhánh đã chọn mất 1 ngọc. |
| Hoàn điểm | Chọn dòng cuối trong K, nhấn **Enter** xem giá rồi **Enter** xác nhận. Hoàn điểm xóa các nhánh đã chọn và tốn 60 bụi. Sách và ngọc đã dùng không được trả lại. |
| Phòng tập **K → T** | **↑ ↓** chọn ô, **← →** đổi tướng trong số đã sở hữu, **E** đổi hệ thử, **K** chọn chiêu, **[ ]** đổi ải. **Enter** đánh boss, **F** tua, **Esc** về. Phòng tập dùng bản sao đội, không thu phí hay trả thưởng. Trận AFK thật vẫn chạy. |
| Tủ đồ | **P** thử cả skin chưa có, **← →** đổi cảnh nếu đủ rộng. **X** đổi riêng ngoại hình. **T** thử bộ Hộ vệ băng hoặc Thiên giới, giữ dáng hiện tại nếu thiếu skin. **Enter** ở danh sách mặc cả skin lẫn chỉ số và bỏ màu bộ của tướng đó. |
| Thú đồng hành | **P** xem hai dạng và thay đổi chỉ số đội. Chọn thú đã có miễn phí. Nhận thú thường tốn 4 bụi, nâng thú đang theo tốn 4 × cấp mới. Khi thú theo đội đạt Lv10, Hộ chủ hồi 5% HP tối đa cho một tướng còn sống bị đánh xuống mức 50% HP trở xuống, một lần mỗi trận. |

**Thử combo đầu tiên** trong phòng tập bằng cách chọn Bram, nhấn E để thử Lửa và giữ Iris hệ Sét. Hai hệ đánh cùng địch trong 2 giây kích hoạt Phá giáp. Lửa và Băng gây Sốc nhiệt, Băng và Sét gây Tê cóng. Xem kết quả để biết combo nào đã xuất hiện.

Sau ít nhất 5 phút vắng mặt, màn trở về liệt kê tiền, EXP, rương theo phẩm, cấp tướng và mốc mới. Nhấn **C** nhận rương và xu. Phẩm trang bị được xác định khi mở rương. Khi nhận đồ Huyền thoại hoặc Thần thoại, nhấn **Enter** để xem danh sách ngay.

## Ẩn cảnh đánh nhau, giữ menu

Bấm **J** để ẩn hoặc hiện cảnh đánh nhau. Game ghi nhớ lựa chọn này trong hồ sơ. Màn hình vẫn có ải, thu nhập, thanh phím và các menu. Đội vẫn kiếm thưởng. Nếu chỉ muốn ẩn trong lần mở này, chạy `./afk --hide-battle`. **V** chuyển sang một dòng, bấm lại để về giao diện trước.

## Chơi thử thách

Bấm **M**, dùng **← →** đổi nhóm, **↑ ↓** chọn và **Enter** mở. **Esc** lùi một cấp. **?** xem hướng dẫn trong hoạt động. Khi thấy **D 1/3**, bấm **D** để đọc tiếp.

**Farm thường** chạy tự động. **F** chọn mục tiêu farm, **R** mở Phù văn (nâng cấp vĩnh viễn dùng chung cho cả đội: vàng, EXP, rương, giờ treo máy, sức mạnh). Chỉ khi đang xem trận thử thách mới có **F** tua nhanh và **Enter** hoặc **Esc** tới kết quả. Tại kết quả, **R** xem lại mà không nhận thêm thưởng. Khi ẩn trận bằng **J**, game đi thẳng tới kết quả. Chiến dịch vẫn chạy nền.

- **Thử thách → Tháp vô tận**. Chọn Cân bằng, Phòng thủ hoặc Đột kích rồi Enter. Tầng N mạnh như ải N × 1,2. Thắng được 3 bụi. Mỗi 5 tầng thêm một rương Cổ và 1 Tinh chất theo chủ đề tầng, mỗi 10 tầng 5 mảnh vạn năng, mỗi 25 tầng 1 Huy hiệu. Tầng thấp hơn 70% ải cao nhất có dòng **Quét nhanh**: nhận thưởng từng tầng mà không phải đánh. Tầng tận cùng 5 có Địa chấn sau 6 giây, tầng tận cùng 0 có Bão lửa sau 10 giây. Dùng Tập để đánh lại tầng vừa thắng, không nhận thêm thưởng. Từ tầng 11, mỗi 10 tầng đổi luật giữa Sương mù, Thành thép, Nước rút và Biển lửa. Nước rút giới hạn 20 giây. Boss Thành thép ở tầng 30, 70… yêu cầu cả đội còn sống.
- **Thử thách → Di tích cổ → Thường hoặc Khó**. Mốc đầu lấy ải kỷ lục (tối thiểu 1) cộng 4 hoặc 8. Chọn hiệu ứng rồi Enter để đánh từng phòng. Đội hồi đầy HP giữa các phòng. Phòng 2 có thể đấu boss để lấy +35% ATK. Từ phòng 3, Cộng hưởng cộng 14% ATK cho mỗi loại lựa chọn đã tích. Đường Khó có thêm boss phòng 4. Esc để chơi tiếp sau. Thua mất hiệu ứng, qua phòng 5 nhận một rương Thiên.
- **Di tích cổ → Thám hiểm**. Chọn đội trước khi vào vì đội và HP được giữ qua 6 điểm. Tại Ngã rẽ, chọn quái lấy 1 đồng hoặc boss lấy 3 đồng. Mua sức mạnh ở Thương nhân hoặc giữ tiền cho Suối cổ. Chọn di vật hoặc tiền, rồi hồi phục hoặc tăng sức mạnh trước trận cuối. Hạ Người canh cổng nhận một rương Thiên.
- **Hôm nay → Săn kho báu**. Thường nhận 5 rương Vàng, Khó đánh boss cao hơn 4 ải nhận 2 rương Cổ, Hiểm đánh boss cao hơn 9 ải nhận 1 rương Thiên. Thua được đổi độ khó. Thắng chỉ nhận một gói mỗi ngày, mở bằng **I**. Boss tuần đổi luật mỗi thứ Hai.

## Chỉnh đội và tìm đồ

- **M → Chiến thuật**. Dùng **← →** đổi tướng, chọn vị trí hoặc chiêu rồi **Enter** đổi thiết lập. Ví dụ, xếp Bram hàng trước, Iris hàng sau và đặt chiêu hồi máu khi đồng đội còn tối đa 50% HP. Chiêu đủ điều kiện được ưu tiên theo thứ tự lắp. Hai hệ đánh cùng mục tiêu trong 2 giây có thể tăng sát thương, xuyên giáp hoặc làm chậm. Xem mô tả bộ 4 món tại đây.
- **M → Cây hồn**. Mỗi hồn thêm một điểm cho Săn đuổi, Hộ vệ hoặc Nhịp độ. Bậc 4 mở nội tại riêng. Đặt lại miễn phí, vẫn giữ thưởng gốc của hồn.
- **I → T**. Dùng **↑ ↓** chọn tiêu chí, **← →** đổi tướng, phẩm, ô đồ hoặc trạng thái nâng cấp và ghép. **0** xóa lọc, **Enter** về Kho. **S** phân giải đồ yếu và **F** ghép ba món trong danh sách đã lọc. **E** tự mặc từ toàn túi.
- **L** xem tối đa 10 thông báo gần nhất. Các thông báo giống nhau liên tiếp được gộp kèm số lần. Báo cáo cho biết sát thương mỗi giây, sát thương phải chịu và hồi máu của từng tướng.
- **Sổ tay & quà → Sưu tập**. Dùng **← →** đổi tab. Tại Trang bị, bấm **G** mở bảng ô đồ và phẩm, dùng phím mũi tên rồi **Enter** xem nguồn kiếm. Album tự cộng thưởng toàn đội khi đạt 25%, 50% và 100% mỗi nhóm. Ô trang bị và phẩm tạo thành một tổ hợp, kể cả khi thăng phẩm. Đồ đặc trưng tính riêng vũ khí chính, giáp và nhẫn của từng tướng. Mỗi 3 món khác nhau cộng 2% vàng. Enter chỉ mở nơi kiếm món hoặc tướng. Sổ quái ghi mốc 100 mạng cho EXP và 500 mạng cho Album mỗi loài.

## Chuyến đầu

1. Nhấn **I → 3 → E** để mở cả 5 rương khởi đầu và mặc đồ tốt nhất. Đội vẫn đánh khi bạn xem menu.
2. **H**, chọn Iris bằng ↓, nhấn **Enter** để nâng một cấp. **X** dùng tối đa số vàng và EXP hiện có cho tướng đang chọn.
3. **Esc** ra trận. Sau 5 đợt quái, đội tự thử boss. Boss phải bị hạ trong 30 giây trước khi HP đội về 0.
4. **V** để treo một dòng. Các cột lần lượt là ải đang đánh, tiến độ, vàng chưa nhận, số rương chưa nhận và thời gian từ lần nhận gần nhất. **Q** hoặc **Z** lưu và thoát. Mở bằng lệnh cũ để tính thời gian vắng mặt, tối đa 12 giờ mỗi lần, có thể nâng tới 32 giờ. Không cần giữ máy thức.
5. Vàng và EXP tự vào ví. **C** nhận rương tích được khi vắng (tự chuyển sang Kho), sau đó **3 → E → S** để mở hết, mặc đồ mạnh nhất và phân giải đồ yếu. **R** nâng Phù văn bằng bụi. Mỗi loại có 20 cấp. Ba cấp đầu chỉ cần bụi. Từ cấp 4, xem mốc ải cần vượt bên cạnh giá. Cấp 13 mở sau ải 30, rồi cứ 10 ải mở một cấp đến ải 100. Các cấp đã mua được giữ nguyên.

Trong Ghostty hoặc Kitty, chạy `afk --chibi` để xem trận dù lần trước đã ẩn bằng **J** hoặc thu gọn bằng **V**. Cần cửa sổ ít nhất 72 × 20 và chương trình `afk-render` đã biên dịch. Nhấn **J** trong game để lưu lựa chọn ẩn hoặc hiện trận.

## Đội hình và trang bị

Ba tướng ra trận có HP riêng, hồi đầy sau từng trận. Bram đỡ đòn và giảm sát thương, Iris chuyên boss, Sora dọn đàn quái, Elin hồi máu. Trong H chọn tướng rồi nhấn 1, 2 hoặc 3 để đổi vào vị trí tương ứng. Khi đội không trụ được, thử thay Sora bằng Elin.

Mỗi món dành cho một tướng. Vũ khí cộng ATK, áo cộng HP và nhẫn tăng ATK theo phần trăm. Trong **G**, dấu ↑ là món tốt hơn đồ đang mặc. Enter mặc thủ công, E chọn món mạnh nhất cho từng vị trí kể cả tướng dự bị. S phân giải vĩnh viễn đồ yếu hoặc ngang chỉ số, giữ đồ có thể nâng và mọi món từ Huyền thoại trở lên. Trong R nhấn D để bật hoặc tắt tự phân giải khi mở rương. Cấp rương được xác định khi nhặt.

## Tự động chiến đấu

- **B** thử ngay boss chưa vượt. **A** bật hoặc tắt tự vượt. Thua sẽ quay lại farm cho đến khi bạn nâng cấp, thay đội hoặc thử lại.
- **F** chọn ưu tiên vàng, EXP, rương, cân bằng hoặc ải cao nhất. Máy chọn trong các ải có thể đánh thắng quái thường. Số liệu mỗi phút là ước tính cho quái thường. **L** xem nhật ký.
- **Click chuột** vào nút, hoặc **Tab / Shift+Tab** chọn nút rồi **Enter**. **?** mở hướng dẫn, **Esc** trở về. Phím mũi tên để chọn trong danh sách.
- Màu mặc định: tiêu đề vàng, phím xanh, mỗi tướng một màu, độ hiếm theo màu. Dùng `--theme monochrome` hoặc biến `NO_COLOR` để tắt.
- Cửa sổ từ 40 × 5 dùng được menu. Khuyến nghị 72 × 21 để xem đội hình và so đồ. Từ 12 dòng sẽ có hoạt cảnh ASCII. Dưới 5 dòng chỉ hiện trạng thái, cần kéo cao để quản lý.

Save tự động sau thao tác, mỗi 10 giây và khi thoát tại `~/.afk-sh/party.json` (thư mục cũ `~/.eclipse-idle` được tự chuyển sang khi mở game lần đầu). Muốn tạo đội riêng chạy `AFK_HOME=~/.afk-second afk`. Không mở đồng thời hai cửa sổ dùng chung save.

Chạy kiểm thử với Python 3.11 trở lên bằng `python3 -m unittest -v`.

## Bản 0.2

- Mỗi đợt có 3–8 quái, HP riêng. Chỉ khi thắng đợt mới cộng số quái hạ và thưởng. Boss có hai giai đoạn. Dưới nửa HP boss đánh nhanh hơn và có thể đánh cả đội.
- Mỗi tướng có HP, mana, nhịp đánh và hồi chiêu riêng. Đội hồi đầy khi vào trận mới. Đồ và tướng mới áp dụng từ trận tiếp theo. Chấm than là chí mạng, dấu cộng là hồi máu, MISS là né.
- Trong H, chọn tướng rồi D. Dùng ← → để xem từng món và các chỉ số tổng. D để về đội. Trong G, ↑ ↓ để so đồ và Enter để mặc. Điểm so sánh và E dùng ước tính cân bằng sát thương với khả năng sống sót. DPS cơ bản tính tốc độ, chí mạng và Dư âm, chưa tính kỹ năng hay hệ số riêng theo loại quái.
- Thường có 0 dòng phụ, Tốt 1, Hiếm 2, Sử thi 3, Huyền thoại và Thần thoại 4. Mỗi món không lặp dòng. Từ Sử thi có thể ra ★ bằng 1,5 lần mức tối đa, làm tròn số nguyên. Từ Huyền thoại có thêm một nội tại. Nội tại trùng tên không cộng dồn.
- Tự phân giải chỉ lọc đồ mới mở. Màn hình kết quả vẫn liệt kê tất cả món đã mở. S trong Kho chỉ xét đồ thuộc bộ lọc hiện tại. Trong G và màn hình kết quả mở rương, S xét toàn túi. Đồ từ Huyền thoại trở lên được giữ lại theo thiết lập mặc định.
- Khi chuyển từ bản 0.1, game sao lưu bản gốc vào party-v1.json cạnh file save. Giữ chỉ số chính, thêm dòng phụ theo phẩm chất. Trận dở bắt đầu lại, bộ đếm đợt trước boss về 0. Ải đã thắng, số quái đã hạ và phần thưởng chờ nhận được giữ lại.

## Bản 0.3

LC là lực chiến ước tính theo sát thương và khả năng sống sót. Tổng LC chỉ cộng ba tướng được chọn. LC không bảo đảm thắng mọi trận. Trong G, mỗi món có mức thay đổi LC của tướng và của đội. Đổi đồ giữa trận sẽ cập nhật LC đội đã chọn ngay, chỉ số chiến đấu đổi từ trận sau.

Giao diện rộng từ 72 × 20. Nhấn M để mở hoạt động, ↑↓ chọn, Enter thao tác, M về danh mục, Esc lùi một cấp.

| Hoạt động | Cách dùng |
|---|---|
| Kỹ năng | K mở kỹ năng, ← → đổi tướng. Enter học hoặc nâng, L lắp hoặc tháo. |
| Thú | Dùng bụi nhận hoặc nâng thú đến cấp 10. Chọn lại thú đã sở hữu miễn phí. |
| Viễn chinh | Cử tướng dự bị trong 5, 30 hoặc 120 phút. Quay lại mục này để nhận thưởng và đưa tướng về. |
| Boss ngày | Ba tầng mỗi ngày. Đánh theo thứ tự và nhận rương từng tầng. |
| Tháp | Chọn chiến thuật cho từng tầng. Độ khó tiếp tục tăng trên tầng 100. |
| Sưu tập | Album và Đồ đặc trưng dùng chung một trang. ← → đổi tab. |

Bản sao save cũ nằm ở party-v2.json trong thư mục save khi nâng từ 0.2. Mỗi lần chuyển sinh có bản sao before-rebirth-N.json riêng.

## Bản 1.0

**Thử ngay** · M → Thử thách → Tháp vô tận → Cân bằng.

**Đồ** · Chọn món trong Kho (I hoặc G, Enter xem so sánh) hoặc H → D, nhấn U. Khóa để bảo vệ, nâng đến +30, ghép bản trùng lấy tối đa 5 sao, thăng phẩm, đổi / khắc / tinh luyện dòng phụ và khảm Rune vào lỗ. Đá đổi dòng, đá khóa, đá thăng phẩm và đá tinh luyện chỉ dùng để chỉnh món đồ, không khảm vào đâu. Nâng sao tiêu hao bản trùng cùng tướng, ô, phẩm chất, chỉ số chính không cao hơn và chưa được bảo vệ. Từ hai món cùng bộ nhận 10% ATK, HP hoặc tốc đánh. Ba món tăng lên 22%. Đồ cũ nhận bộ khi mở U. Phân giải bằng S là vĩnh viễn. Trong Kho bấm **A** để bật/tắt tự phân giải và chọn phẩm chất tối đa (mặc định bật cho save mới, phân giải tới Sử thi). Đồ mạnh hơn theo điểm ước tính, đã khóa, độc bản, đã nâng hoặc đã đổi dòng được bảo vệ.

**Đội hình** · M → Đội hình lưu giữ vị trí, kỹ năng, trang bị và thú. Bật tự đổi để áp dụng theo hoạt động. Nếu tướng đang viễn chinh, game dùng đội chính.

**Sau ải 100** · M → Độ khó. Hard đánh vào hàng sau, Nightmare giảm hồi máu, Hell giảm sát thương đòn không chí mạng, Abyss tăng tốc boss và lặp 100 ải với độ khó tăng dần. Có thể trở lại các chế độ đã mở. Chuyển sinh đặt lại mốc từng độ khó và đội hình lưu, giữ quyền mở độ khó và chuyên môn.

**Thử thách** · Boss Rush gồm 5 boss liên tiếp. Đấu gương gặp bản sao đội mình. Boss tuần đặt lại vào thứ Hai.

**Thống kê** · M → Thống kê 30 phút hoặc `afk stats`. Chỉ tổng hợp trận chiến dịch đã kết thúc, theo tối đa 30 nhóm phút. Phím V thu gọn. Chạy `afk --minimal` nếu chỉ cần ải, vàng chờ nhận và số rương.

**Hardcore** · `afk --hardcore` tạo save riêng trong thư mục hardcore. Thua quái hoặc boss chiến dịch sẽ dừng đội đó vĩnh viễn. Chọn AFK_HOME mới để chơi lại. Nên tắt tự vượt bằng A nếu muốn tự cân nhắc khi nào đánh boss.

**Sao lưu** · Thoát bằng Q trước khi chạy `afk backup`. Khôi phục bằng `afk restore /đường/dẫn/bản-sao.json --yes`. Game ghi thêm một bản sao trước khi khôi phục. Giữ nguyên cùng cấu hình mod khi khôi phục.


## Bản 1.1

- Đánh thắng mỗi đợt hoặc boss chiến dịch, từng tướng trong đội thực chiến nhận 100% EXP, từng tướng dự bị đã mở nhận 30%. Phần lẻ được giữ. Đóng game vẫn tự lên cấp, không cần nhấn C. EXP chung vẫn nhận qua C và dùng cùng vàng trong H. Nâng thủ công giữ lại điểm EXP cá nhân đang tích.
- Từ cấp 5, lượng EXP cần cho mỗi cấp tăng nhanh hơn. Nâng tay và tự lên cấp dùng cùng ngưỡng EXP. Nâng tay dùng kho EXP chung và vàng. Quái tinh anh cho gấp đôi vàng, EXP chung và EXP cá nhân. Từ Hard, thưởng vàng và EXP tăng liên tục qua các mốc 100 ải.
- ATK và HP cơ bản tăng 15% giá trị gốc mỗi cấp. Rèn cộng 6% chỉ số chính gốc mỗi bậc, mỗi sao cộng 18% trước khi tính hiệu suất giảm dần. Với chỉ số chính dạng %, phần vượt 12 điểm (% ATK, HP, sát thương chí mạng hoặc sát thương boss) hoặc 6 điểm (các loại khác) đóng góp ít dần. Số hiển thị đã tính hiệu ứng này. **Hút máu không có trần tổng**. Ví dụ, 120% hút máu với 100 sát thương thực gây ra hồi 120 HP nếu còn thiếu đủ máu. Từ Nightmare, lượng hồi giảm 20%. Tướng vẫn có thể gục trước khi đánh được đòn tiếp theo.
- **H → D → ?** mở bảng chỉ số. Bấm **D** chuyển trang, **Esc** quay lại. Chí mạng tối đa 100%, giảm sát thương, giảm hồi chiêu và kháng tối đa 75%, né 65%, chặn 50%, hồi HP mỗi lượt 10%, xuyên giáp 60 điểm. Xuyên giáp dư không làm giáp địch âm. Tốc đánh không có trần trên bảng nhưng hai đòn cách nhau ít nhất 0,3 giây.
- H hiện thanh EXP, cấp và mốc mở chuyên môn tiếp theo. M → Chuyên môn để chọn nhánh ở cấp 3, 6 và 9. Giữ các nhánh đã mở sau chuyển sinh, reset cấp và EXP cá nhân. Tướng đang mặc đồ cao cấp vẫn dùng được món đó sau khi tháo và mặc lại.
- Cấp đồ từ rương dao động ±3 so với cấp gốc, tối thiểu 1. Rương thường cấp 1 luôn cho đồ cấp 1. Đồ trực tiếp từ boss và rương boss mới có 20% cơ hội vượt cấp gốc 5 cấp. Đồ rèn vẫn theo cấp ải. Rương cũ không lưu nguồn boss nên dùng quy tắc thường.
- Món có × cần tướng đạt cấp bằng cấp đồ. Tự mặc bỏ qua và phân giải giữ lại món chưa đủ cấp. ↑ là món mặc được và tăng điểm đánh giá. Ở màn hình mở rương, G tìm đúng món trong túi, D đổi giữa so sánh và chi tiết. ↑↓ chọn món, ←→ chuyển trang nếu có. Mở cửa sổ từ 82 cột để thấy danh sách và bảng so sánh cạnh nhau.

[Xem bảng tướng, skin, quái và pet chibi](chibi/roster.png) · [Xem ba cảnh viễn chinh](chibi/expedition.png)

## Thành tựu, nhiệm vụ ngày và tuần, Vòng quay

**M → Hôm nay → Nhiệm vụ ngày**. Mỗi mục hoàn thành tự cộng 20 điểm. Chọn từng dòng và nhấn **Enter** để nhận quà trước 0 giờ địa phương, kể cả quà mốc.

| Mục tiêu | Ngày | Bụi ngày | Tuần | Bụi tuần |
|---|---:|---:|---:|---:|
| Hạ quái chiến dịch | 30 | 30 | 2.000 | 150 |
| Mở rương trong Kho | 3 | 35 | 40 | 150 |
| Hạ boss chiến dịch | 1 | 45 | 10 | 200 |
| Cường hóa hoặc lên sao trang bị | 1 | 30 | 10 | 150 |
| Thắng tầng Boss ngày | 1 | 50 | 7 | 200 |
| Vượt tầng Tháp, kể cả quét | 2 | 50 | 10 | 200 |
| Nhận quà viễn chinh | 1 | 40 | 7 | 150 |

- **40 điểm** nhận 3 sách kỹ năng.
- **80 điểm** nhận 3 mảnh vạn năng.
- **100 điểm** nhận 1 Xu Thiên.
- **140 điểm** nhận 1 rương Thiên.

**M → Hôm nay → Nhiệm vụ tuần**. Tiến độ cộng dồn độc lập với việc nhận quà ngày. Nhấn **Enter** để nhận từng mục trước 0 giờ thứ Hai.

- Mới chơi chỉ có **Bram** và **Iris**. Mở thêm tướng ở **M → Hôm nay → Thành tựu** theo thứ tự: Sora (hạ 300 quái) → Elin (thắng 3 boss) → Kael (mở 40 rương) → Nox (rèn 10 lần) → Runa (thắng 12 boss) → Mira (hạ 20.000 quái). Mỗi mốc bắt đầu tính khi bạn đã nhận tướng của mốc trước.
- **Xu Thiên** rơi với tỉ lệ 0,01% mỗi quái hạ được (cả khi AFK). Thanh tmux nháy "✦ XU THIÊN!" khi nhặt được.
- **M → Hôm nay → Vòng quay**. Mỗi lượt tốn 1 Xu Thiên. Tỷ lệ cơ bản cho từng lượt gồm mảnh tướng 30%, sách 25%, rương Cổ 24%, rương Thiên 12%, skin thường hoặc hiếm 4%, thú 2%, danh hiệu 1,2%, Thần khí 1%, skin siêu hiếm 0,5% và tướng siêu hiếm 0,3%.
- Mỗi lần quay trúng tướng siêu hiếm, bộ đếm quay về 0. Nếu 59 lượt liên tiếp chưa trúng, lượt 60 chắc chắn nhận Lyra hoặc Vex. Hai tướng này được cộng 10% ATK và HP cơ bản trước khi làm tròn. Ưu tiên tướng chưa có, trùng tướng nhận 10 mảnh. Hết skin phù hợp nhận 2 mảnh. Đủ danh hiệu hoặc tất cả thú của vòng quay đã tối đa nhận 3 mảnh. **L** xem lại từng phần thưởng.
- **M → Tủ đồ**: mặc skin (đổi hình trong trận, +3% đến +10% một chỉ số). **M → Danh hiệu**: danh hiệu cộng chỉ số cho cả đội.
- **Sự kiện tuần**: mỗi tuần có 3 skin nổi bật (dễ ra hơn ở vòng quay, rẻ hơn 1 xu ở cửa hàng) và một danh hiệu tuần. Thứ Bảy, Chủ Nhật tỉ lệ rơi xu gấp đôi.
- **Mảnh tướng**: trùng tướng siêu hiếm → 10 mảnh; trùng skin → 2 mảnh; vòng quay cũng cho 1–3 mảnh. Đủ 10 mảnh riêng của cùng một tướng, vào **M → Tăng sao** (hoặc bấm **S** ở Tủ đồ, thẻ nhân vật) để lên sao, mỗi sao +5% ATK và HP, tối đa 5 sao. Trang Tăng sao cho xem trước ATK và HP sau khi lên sao.
- **M → Cửa hàng xu**: mua đúng skin muốn (3 / 6 / 12 xu), danh hiệu tuần (8 xu), rương Thiên (2 xu), 5 mảnh (3 xu).
- **M → Mốc danh hiệu**. Hạ 100.000 quái, mở 1.000 rương, rèn +30, quay 100 lượt, mở 8 tướng, thắng 100 boss. Mỗi thành tựu thưởng danh hiệu có chỉ số và **khung tên** (ví dụ ⟦Bram⟧).
- Save cũ (bản 5) được sao lưu thành `party-v5.json` trước khi chuyển. Tướng ngoài Bram và Iris bị khóa lại nhưng vẫn giữ cấp, đồ và kỹ năng.

## Trang bị 10 ô

- Mỗi tướng có 10 ô: **Vũ khí chính, Vũ khí phụ, Nón, Giáp, Găng, Giày, Dây chuyền, Bùa, Nhẫn, Bông tai**.
- Mỗi món có **1 chỉ số chính** random theo loại đồ (ví dụ Găng: ATK, tốc đánh, chí mạng hoặc % ATK; Bông tai: chí mạng, ST chí mạng, tốc đánh hoặc né) và **2–7 dòng phụ** theo phẩm (Thường 2 … Thần thoại 7). Đồ cũ được bù thêm dòng khi save chuyển sang bản 7.
- Thẻ nhân vật (**H → D**): lưới 2×5 ô. **← →** hoặc click chọn ô, **↑ ↓** hoặc con lăn chuột cuộn danh sách đồ dư (bên trái hiện đủ chỉ số của món đang chọn), **Enter** mặc món đó (đổi sang món nào cũng được), **E** tự mặc đồ tốt nhất, **[ ]** đổi tướng.
- Vòng quay có thêm 3 thú hiếm: **Rồng con** (+chí mạng), **Phượng hoàng** (+hút máu), **Kỳ lân** (+ST boss). Trùng thì thú lên cấp.

## Kho và chìa khóa boss

- **I (Kho)**: dòng đầu là Vàng, Bụi, ✦ Xu Thiên và ⚷ chìa khóa boss đang có; dòng hai là số rương từng loại. Bên dưới là **toàn bộ trang bị chưa mặc** (món ↑ mạnh hơn đồ đang mặc lên đầu), ↑↓ chọn, Enter xem chi tiết và mặc. 1 / 2 / 3 vẫn mở rương.
- **Boss cần chìa khóa**: mỗi ải có boss riêng (ví dụ ải 45 là Dơi Thủ Lĩnh, ải 30 là Chúa Tể Ma cây) và chìa riêng. Quái thường ở ải nào rơi chìa của boss ải đó (0,1%/quái). Chìa ải này không mở được boss ải khác. Khi chưa có chìa boss mới, đội tự farm ở ải boss để săn chìa.
- Chìa chỉ bị dùng khi **thắng** boss; thua thì vẫn giữ. Có chìa của ải cũ thì vào **M → Chọn ải**, chọn ải đó rồi bấm **B** để đánh lại boss lấy rương boss.
- **M → Chọn ải**: chọn ải để farm khi ải hiện tại quá khó (thua thì đội tự lùi 1 ải); dòng đầu là Tự động.
- Đồ **Huyền thoại** có vệt sáng chạy qua tên phẩm, đồ **Thần thoại** đổi màu cầu vồng, trong Kho và ô trang bị. Thay đồ không đổi màu tướng. Tướng giữ ngoại hình mặc định hoặc skin đang mặc.
- **Tủ đồ và Thú đồng hành** hiện hình lớn có chuyển động bên cạnh danh sách khi terminal từ 72×19 trở lên. Skin Siêu hiếm có hào quang xoay quanh, thú đã tiến hóa có vương miện và hào quang.
- **Thú đồng hành**: sưu tầm được là cộng chỉ số ngay, thú đang chọn (◆) cộng ×1,5 và đi theo đội trong trận. Có thêm Mèo vàng (+vàng), Cú tuyết (+EXP), Sóc kho báu (+tỉ lệ rương, chỉ ở Vòng quay).
- **Tủ đồ** hiện mọi skin của tướng, kể cả skin chưa có (ghi cách lấy), kèm hình xem trước.
- Thẻ nhân vật có hàng tab tướng ở trên cùng (click hoặc **T** để đổi) và 3 cột: đồ đang mặc, món đang chọn (dòng `+` là dòng phụ mới), danh sách đồ dư.

## Boss, chìa, đồ và vòng quay (bản mới)

- **Đặc tính boss**: mỗi ải boss trong một vùng có một đặc tính thật trong trận: Gai (phản 8% sát thương), Hung tợn (+25% đòn), Thiêu đốt (đốt cả đội 3% HP mỗi đòn), Thủ lĩnh (+20% HP, đánh nhanh), Bóng ma (né 18%), Cổ đại (giảm 20% sát thương nhận), Huyết nguyệt (hút 40%), Băng giá (làm chậm đội 15%), Chúa tể (nổi giận ở 70% HP, +15% đòn). Xem ở **M → Chọn ải**.
- **Ghép chìa**: trong Kho bấm **K** để ghép 3 chìa của ải đã qua thành 1 chìa boss mới.
- **Bộ vùng**: đồ nhớ vùng rơi ra. Mặc 4 món cùng vùng: +6% ATK và HP; 6 món: +10% chỉ số riêng của vùng; 8 món: thêm +25%.
- **Khắc dòng** (lò rèn, 20 bụi): giữ nguyên một dòng phụ, random lại các dòng còn lại.
- **Pet tiến hóa** ở Lv10: đổi hình, đổi tên, bonus ×1,5.
- **Vòng quay** có màn hình quay riêng: con trỏ chạy quanh vòng rồi chậm dần, dừng ở giải tốt nhất; Enter quay tiếp, phím bất kỳ để xem ngay.
- Phân giải ở Kho giờ ở lại Kho và báo số món đã phân giải, số món giữ lại và lý do.

## Người mới, mở tính năng và chơi lại

- Save mới có **hướng dẫn 7 bước** ở cuối màn hình: bấm I mở Kho, 3 mở hết rương, E tự mặc, Esc về màn chính, H xem đội, K xem kỹ năng, M mở menu. Mỗi bước giải thích phím đó làm gì và chờ bạn làm đúng mới sang bước sau.
- **Menu M mở dần theo ải**: lúc đầu chỉ có Kỹ năng, Đột phá, Chọn ải, Thành tựu, Nhiệm vụ ngày, Sưu tập, Tủ đồ. Ải 5 mở Tháp, Boss ngày, Tăng sao. Ải 10 mở Thú, Vòng quay, Cửa hàng xu. Ải 20 mở Hầm ngục, Rune, Viễn chinh, Săn kho báu. Ải 30 mở Sổ quái, Thành tựu, Danh hiệu, Thống kê. Ải 45 mở Di tích cổ, Boss tuần. Ải 60 mở Boss Rush, Đấu gương, Chiến thuật, Đội hình lưu. Chơi nhẹ thì khoảng 5 ngày mở đủ. Mục mới có dấu ✦, mở lần đầu hiện hướng dẫn ngắn. Menu ghi luôn mục sắp mở.
- **Hành trình** ở màn chính: câu chuyện vùng, tóm tắt 30 phút (đợt thắng, vàng, EXP, rương) và các sự kiện mới nhất (thắng boss, rương, lên cấp, chìa, Huy hiệu, mở tính năng). Hiển thị tối đa 10 sự kiện gần nhất tùy chiều cao cửa sổ. Ẩn trận (J) có mục Nhật ký.
- **Chơi lại từ đầu**: M → Sổ tay & quà → Chơi lại từ đầu, chọn Xóa rồi bấm Enter lần nữa trong 10 giây. Game giữ 1 bản sao `party-before-reset-….json`. Xóa cả bản sao: `afk reset --yes --purge`.
- Ba thứ dễ nhầm: **Huy hiệu và Tinh chất** dùng để đột phá tướng · **Rune** khảm vào đồ · **Phù văn** (R) là nâng cấp chung cho cả đội, mua bằng bụi. Ngọc khảm cũ (Ruby, Onyx, Opal) đã bỏ; ngọc trong save cũ tự đổi thành Rune ★3 cùng chỉ số.

## Hình thái và Hóa Thần

![Chuyển động của Bram, Iris và Sora](hero-motion.gif)

Trong Tủ đồ màu, tướng thở, lấy đà, bước lên rồi trở về tư thế ban đầu. Chọn hiệu ứng thấp để bỏ động tác ra đòn khi xem đồ, hoặc dùng `--no-animation` để xem dáng đứng yên. Trong trận, động tác theo nhịp đánh thực tế.

Trong [gallery](gallery.html), chọn một hình thái rồi kéo thanh **Khung** để tạm dừng và xem từng tư thế. Khi thanh được chọn, dùng ← hoặc → để tua từng khung. Bấm **Phát** để xem tiếp.

Mỗi tướng có năm dáng. Đột phá thành công ở Lv50, 100 và 150 mở ba dáng tiếp theo. Khi trùng sinh lần đầu ở **Lv200**, tướng mở Hóa Thần và hiệu ứng cho một chiêu riêng. Các lần trùng sinh sau thêm dấu ✦ trong Tủ đồ. Save đã vượt mốc tự nhận hình thái.

Vào **M → Tủ đồ**. Dùng `[` và `]` để xem các mốc, kể cả mốc khóa. Bấm **P** để xem thử trong trận. **G** ghim dáng đã mở cho tướng hiện tại. Bấm **G** trên dáng đang ghim để trở lại chế độ tự đổi. Ghim hình thái không đổi skin, chỉ số hay chi phí nâng cấp.

Chọn giao diện `--theme color` để xem pixel màu. Tủ đồ dùng hình 24×24 từ 72 cột × 19 dòng và chuyển sang 48×72 từ 88 cột × 44 dòng. Từ 80 cột × 24 dòng ở chế độ màu, cả 10 tướng có động tác lấy đà, ra đòn và thu chiêu theo nhịp trận. Từ 160 cột × 44 dòng, nhân vật có thêm không gian để bật nhảy và lộn nhào. Bấm **Y** ở màn hình chính để chọn **Normal** hoặc **Ultra**. Để xem lại một chiêu, vào **K**, chọn kỹ năng chủ động rồi nhấn **P**. Dùng **Esc** để quay lại. Cửa sổ nhỏ hơn dùng bản pixel thu gọn. Thanh tmux hiển thị biểu tượng tướng và bậc hình thái. Khi dùng `--no-animation`, màn biến hình hiện ngay dáng mới. [Xem cả 50 hình thái trong gallery](gallery.html).

## Đột phá và trùng sinh

- Tướng tự lên cấp tới **Lv10, 20, 30…** rồi dừng. EXP tiếp theo vào **EXP chờ** (giữ tối đa đủ 10 cấp), phần dư thành EXP chung. Đột phá hoặc trùng sinh dùng EXP chờ để tăng tối đa **1 cấp**. Nếu chưa đủ, tiến độ được giữ ở EXP cá nhân. Phần dư chuyển sang EXP chung, kể cả phần lẻ. Vào **H**, chọn tướng rồi nhấn **Enter** để dùng vàng và EXP chung nâng 1 cấp hoặc **X** để nâng tối đa đến trần đã mở.
- **H → P** hoặc **M → Đột phá**. Đột phá luôn tự bấm. Mỗi mốc cần: đã qua ải (Lv÷2 ở Normal), vàng và **Huy hiệu**. Mốc lớn Lv50/100/150 cần thêm **Tinh chất** và mảnh tướng.
- Mỗi lần đột phá +5% ATK và HP và 1 điểm kỹ năng. Mốc lớn +10% và 3 điểm.
- **Huy hiệu** rơi theo vùng ải và mang sao theo độ khó: Đồng (ải 1–30), Bạc (31–60), Vàng (61–90), Bạch kim (91–100). ★1 là Normal, ★2 là Hard… Không ghép lên bậc. Huy hiệu ★1 không dùng cho mốc của Hard.
- **Tinh chất** (Thánh, Lửa, Băng, Sét theo hệ tướng): Boss ngày T2 Lửa, T3 Băng, T4 Sét, T5 Thánh, T6–CN tự chọn bằng ← →. Tháp cho 1 Tinh chất theo chủ đề tầng mỗi 5 tầng. Đền Huy hiệu có thể rơi thêm Tinh chất ngẫu nhiên.
- **Lv200 là giới hạn của Normal.** Phá ải 100 Normal để **trùng sinh** tướng: giữ cấp, giới hạn +100, +20% chỉ số gốc, kỹ năng tối đa +5, mở nhánh Thức tỉnh và nhận hồn cho Cây hồn. Cần Hồn Tinh, Huy hiệu Bạch kim, Tinh chất, mảnh và vàng. Trùng sinh 4 lần thì hết giới hạn.
- **Tháp theo mùa**: mỗi mùa 14 ngày. Hết mùa Tháp về tầng 0 và trả 10 bụi mỗi tầng cùng 1 mảnh vạn năng mỗi 5 tầng của mùa trước.
- **M → Boss ải 100** (sau khi phá Normal): mỗi ngày đánh lại boss ải 100 của một độ khó đã phá, nhận 1–2 Hồn Tinh và 1 Huy hiệu Bạch kim. Boss tuần thêm 3 Hồn Tinh.
- **Mảnh vạn năng** hiện ở đầu trang Đột phá và Tăng sao. Nhấn **U** hoặc chạm nút Tự bù để bật/tắt. Mặc định bật, ưu tiên dùng mảnh riêng rồi bù phần thiếu khi đột phá và trùng sinh. Tăng sao chỉ nhận mảnh riêng. Nguồn mảnh vạn năng gồm Boss ngày 3 mỗi tầng, Tháp 5 mỗi 10 tầng, boss mốc 10 chiến dịch 3, Boss tuần 15, đổi 100 bụi lấy 1 (5 lần mỗi ngày, ở trang Tăng sao). Viễn chinh cho mảnh riêng của tướng được cử: 1 / 3 / 8.
- Chuyển sinh kiểu đặt lại tài khoản đã bỏ. Hồn giờ nhận khi trùng sinh tướng. Save cũ giữ nguyên cấp và hồn: tướng đã vượt mốc nhận sẵn các lần đột phá và trùng sinh tương ứng.

## Boss riêng và `afk gallery`

- **Boss ngày** đổi theo thứ: T2 **Viêm Ma Vương** (Lửa), T3 **Băng Hậu** (Băng), T4 **Lôi Thần** (Sét), T5 **Thiên Kỵ Sa Ngã** (Thánh). T6, T7, CN là boss của hệ bạn chọn bằng ←→.
- **Hầm Rune** do **Cự Nhân Rune** canh giữ, **Đền Huy hiệu** do **Bát Kỳ Xà Vương**.
- Chạy `afk gallery` (hoặc `afk gallery | less -R`) để xem có màu mọi boss, skin tướng và thú.

## Đánh liên tiếp trong Tháp và Hầm ngục

- **Enter** đánh một tầng. Khi thắng, nhấn **N** hoặc chọn **Đi tiếp** để vào tầng mới.
- **A** bật tự đánh. Trong Tháp, đội giữ thế đánh đã chọn. Trong Hầm ngục, mỗi tầng thắng tốn một vé. Nhấn **A** lần nữa ở màn kết quả để dừng.
- Tự đánh dừng khi thua, hết vé hoặc hoàn thành hầm. Mỗi hầm lưu riêng tầng cao nhất đã qua. Khi mở lại, con trỏ chọn tầng chưa vượt đầu tiên.
- Trên điện thoại, chọn **Tự đánh liên tiếp** hoặc **Đi tiếp**. Chuyển ứng dụng sẽ tắt tự đánh.

## Rune và Hầm ngục

- **Rune** đính vào lỗ của trang bị. Số lỗ theo phẩm: Thường 0, Tốt 1, Hiếm 1, Sử thi 2, Huyền thoại 3, Thần thoại 4.
- Mỗi chỉ số một loại Rune: Sát (ATK), Thọ (HP), Tốc, Bạo (chí mạng), Nộ (ST chí mạng), Hộ (giảm ST), Ảnh (né), Huyết (hút máu), Diệt (ST boss), Xuyên (xuyên giáp), Linh (ST nguyên tố), Thời (giảm hồi chiêu).
- Bậc ★1–★6. Chỉ số chính random 70–100% của bậc, từ ★4 có 1–3 dòng phụ random. Cường hóa tới +10 bằng vàng và bụi: mỗi cấp +8% chỉ số chính, +3/+6/+9 một dòng phụ tăng 50%. 4 Rune cùng loại trên một tướng cho thêm chỉ số loại đó.
- **Ngộ Đạo** (★4–★6, rất hiếm): +1 tới +3 cấp cho chiêu chủ động ở ô ghi trên Rune, **được vượt giới hạn cấp**.
- Khảm và tháo: chọn món trong Kho → **U** → dòng "Rune ô …" (Enter khảm Rune tốt nhất hoặc tháo ra, miễn phí). **M → Rune**: tự khảm cho cả đội, cường hóa, phân giải Rune ★1–★2.
- **M → Hầm ngục**: ←→ đổi giữa **Hầm Rune** và **Đền Huy hiệu**. Mỗi hầm 10 tầng, tầng f mạnh như ải 10×f. Chung 10 vé mỗi ngày. Lần đầu phải thắng, tầng đã qua thì quét nhanh. Thua không mất vé. Hầm Rune: mỗi lượt 33–60% rơi Rune, tầng cao rơi bậc cao, Ngộ Đạo từ tầng 6. Đền Huy hiệu: 1–2 Huy hiệu theo tầng và có thể thêm Tinh chất.

## Kỹ năng (save bản 8)

- Mỗi tướng có **bộ kỹ năng riêng**: 6 chiêu chủ động và 8 nội tại. Chọn lắp tự do, kết hợp thế nào cũng được.
- Ô: 2 chủ động (Lv100 và trùng sinh 2 thêm 1), 3 nội tại (Lv60 và Lv150 thêm 1).
- Chiêu mở theo mốc đột phá: chủ động ở Lv1, 1, 20, 50, 100, 150; nội tại ở Lv1, 1, 1, 20, 40, 70, 120, 180.
- **Cấp kỹ năng tối đa = cấp tướng ÷ 5** (Lv40 → tối đa Lv8). Chủ động tối đa Lv20, mỗi lần trùng sinh +5. Nội tại tối đa Lv10.
- **Điểm kỹ năng**: 1 điểm lúc đầu, cộng 1 mỗi 2 cấp, 1 mỗi lần đột phá (3 ở mốc lớn), và thêm từ rương boss ngày.
  - Nội tại: 1 điểm mỗi cấp, tối đa Lv10.
  - Chủ động: 1 điểm cộng sách mỗi cấp, tối đa Lv20.
- Chủ động có **nhánh** ở Lv5, 10, 15 và **Thức tỉnh** ở Lv20 (cần trùng sinh 1), chọn 1 trong 2–3. Ví dụ: +25% sát thương hoặc hồi chiêu nhanh hơn; đổi hệ Lửa / Băng / Sét; thêm 1 đòn hoặc đánh nhiều mục tiêu hơn. Đổi lựa chọn đã chọn tốn 1 ngọc kỹ năng.
- Nội tại đặc biệt: phản đòn, giảm sát thương cho đồng đội, sống lại 1 lần, hồi máu khi hạ quái, đánh thêm đòn, gây cháy, kết liễu, hồi năng lượng nhanh, mạnh lên khi mất máu.
- **M → Kỹ năng** (hoặc K ở thẻ tướng):
  - Enter: học hoặc nâng.
  - L: lắp hoặc tháo.
  - **1 / 2 / 3 / 4** chọn nhánh theo mốc cấp chiêu. Trên màn hình từ 90 × 22, cột phải hiển thị hiệu ứng, điều kiện nâng và các nhánh. Nhấn **D** khi có nhiều trang.
  - ← →: đổi tướng.
  - Có tự cộng điểm khi lên cấp (bật mặc định) và hoàn toàn bộ điểm (60 bụi).
- Save cũ chuyển sang bản 8 tự động. Cây thiên phú, hai nhánh Công/Thủ và Chuyên môn bị bỏ, toàn bộ điểm được hoàn lại. Cấp chiêu cũ chuyển sang chiêu đầu tiên. Bản cũ được sao lưu thành `party-v7.json`.

## Độ khó, chìa, trận thua

- Từ ải 60, máu quái tăng mạnh (khoảng ×7 ở ải 100). Sát thương quái tăng chậm hơn, nên không bị chết 1 đòn.
- Cứ 5 đợt quái có 1 **quái tinh anh**: máu ×3, kèm Giáp dày, Gai, Nhanh hoặc Tái sinh. Thưởng ×2.
- Boss từ ải 20 **kháng 1 hệ** (giảm 40% sát thương của hệ đó). Từ ải 30 boss có **giai đoạn 3 Cuồng bạo** khi còn dưới 25% máu.
- Sau mỗi lần rơi chìa phải hạ thêm 500 + 30×(số ải) quái thì chìa mới rơi tiếp. Boss đã hạ vẫn rơi chìa để đánh lại.
- **M → Trận thua**: sát thương gây ra, nhận vào, hồi máu và lúc chết của từng tướng, cùng gợi ý cụ thể (thiếu sát thương, chết sớm, boss kháng hệ…).
- Mở game sau khi vắng hơn 5 phút sẽ hiện tóm tắt: số quái, boss, chìa, đá, rương nhận được.

## Đá cường hóa

| Đá | Rơi ở | Dùng |
|---|---|---|
| ◆ Đổi dòng | Mọi ải, boss | Đổi 1 dòng phụ (hết đá thì tốn 25 bụi) |
| ◈ Khóa dòng | Từ ải 30, boss | Khắc: giữ 1 dòng, đổi hết các dòng còn lại |
| ⬙ Thăng phẩm | Từ ải 50, boss, rương boss ngày | Nâng phẩm +1: chỉ số chính tăng, thêm 1 dòng. Thất bại giữ đồ, lần sau +5% |
| ✧ Tinh luyện | Boss ải chẵn chục, rương boss ngày | Đẩy 1 dòng lên bậc cao hơn |

- Ải càng cao rơi đá càng nhiều. Trang Chọn ải ghi rõ ải nào rơi đá gì.
- Rương thông thường không rơi **Thần thoại**. Có thể thăng phẩm, ghép 3 món hoặc nhận Thần khí từ Vòng quay.

## Boss ngày, đồ Huyền thoại, đội hình

Vào **M → Hôm nay → Boss ngày**, chọn tầng rồi nhấn **Enter**. Hạ theo thứ tự, mỗi tầng nhận thưởng một lần trong ngày. Thua được thử lại miễn phí. Xem tỷ lệ ở màn hình chọn tầng, bấm **D** để đọc tiếp và **L** để xem lại quà.

| Tầng | Ải | HP so với boss cùng ải | Sát thương đòn đánh | Chắc chắn | Hai lượt thêm độc lập |
|---|---|---|---|---|---|
| 1 | Mốc | ×3 | ×1,6 | 25 bụi và 1 quà | 45% và 10% |
| 2 | Mốc +5 | ×6 | ×2,2 | 50 bụi và 2 quà | 55% và 15% |
| 3 | Mốc +10 | ×10 | ×3 | 75 bụi và 3 quà | 65% và 20% |

Mốc ở Normal là ải kỷ lục, tối thiểu 1. Từ Hard, dùng ải cao nhất đã vượt ở độ khó đang chơi, tính cả độ sâu Abyss. Sau 15 giây, boss **Cuồng nộ**, đòn đánh mạnh thêm 50%. Nếu gục sớm, thử đổi hàng trước và thêm hồi máu. Nếu hết giờ, tăng sát thương boss và ưu tiên chiêu dồn sát thương.

Mỗi lượt thêm thành công cho 1 quà. Ví dụ, tầng 3 có thể nhận 3–5 quà và xác suất đủ 5 quà là 65% × 20% = 13%. Mỗi quà được chọn riêng, có thể trùng.

| Loại | Tỷ lệ mỗi quà | Loại | Tỷ lệ mỗi quà |
|---|---|---|---|
| Sách kỹ năng | 28% | Đá tinh luyện | 18% |
| Điểm kỹ năng | 12% | Ngọc kỹ năng | 15% |
| Đá thăng phẩm | 9% | Mảnh tướng | 8% |
| Xu Thiên | 5% | Đồ Huyền thoại | 2% |
| Thú hiếm | 2% | Danh hiệu Thợ săn bình minh | 1% |

Danh hiệu trùng chuyển thành đồ Huyền thoại. Thú đã tối đa chuyển thành 120 bụi.

- **Dòng huyền thoại** đổi cách tướng đánh: Lửa vĩnh cửu, Bất diệt, Phản kích, Song kích, Đao phủ, Hộ thể, Tâm tĩnh, Huyết chiến.
- **Phối hợp đội**:
  - 2 tướng cùng hệ: +15% sát thương nguyên tố.
  - 3 hệ khác nhau: +8% ATK.
  - Có tank và tướng hồi máu: +10% HP.
- **M → Đội hình lưu**: lưu đội, kỹ năng và đồ đang mặc. Dùng lại sẽ mặc đúng những món đã lưu nếu chúng còn trong túi.
- Màn chính có dòng **▸ Nên làm** gợi ý việc cần làm tiếp.
- Album, thông thạo vũ khí và ghép 3 món cùng tướng, ô và phẩm (Kho → F) vẫn như trước.


### Chibi trong terminal

Trong Ghostty hoặc Kitty, chạy `afk --chibi` ở cửa sổ từ 72×20. CLI gửi trạng thái trận đấu cho `afk-render` vẽ bằng Rust. Khi ẩn trận bằng **J** hoặc thu gọn bằng **V**, game giải phóng tiến trình vẽ. Dùng `afk dots` để xem 16 cặp đấu mẫu. Dùng **← →** để đổi cặp, **Space** để tạm dừng, **V** để chuyển sang màn trình diễn của Vex, Kael và Mira và **Q** để thoát. Chế độ mẫu không đọc hay ghi save.

Từ thư mục gốc của mã nguồn, dùng Rust stable, Cargo và trình biên dịch C để chạy `cargo build --release --locked --manifest-path renderer/Cargo.toml`. Chạy lại lệnh này sau khi sửa phần vẽ hoặc tài sản nhúng. Nếu cài CLI bằng pipx, chạy `cargo install --locked --path renderer` và thêm thư mục chứa `afk-render` vào PATH. Chế độ này không cần Node.js hay Chrome. Không có renderer, game vẫn chạy với hình ký tự. Khi dùng tmux, game bật tạm `allow-passthrough` cho pane đang chơi rồi khôi phục khi thoát. Đặt `AFK_NO_DOTS=1` để dùng giao diện ký tự.
