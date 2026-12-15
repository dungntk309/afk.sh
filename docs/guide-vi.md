# AFK.sh · Idle RPG

Chạy `afk` trong Terminal hoặc `./afk` tại thư mục này. Game dùng Python 3 trên macOS, không cần mạng hay thư viện ngoài. Dùng bộ gõ ABC nếu phím tắt bị bộ gõ tiếng Việt giữ lại.

## Chuyến đầu

1. Nhấn **I → 3 → E** để mở cả 5 rương khởi đầu và mặc đồ tốt nhất. Đội vẫn đánh khi bạn xem menu.
2. **H**, chọn Iris bằng ↓, nhấn **Enter** để nâng một cấp. **X** dùng tối đa số vàng và EXP hiện có cho tướng đang chọn.
3. **Esc** ra trận. Sau 5 đợt quái, đội tự thử boss. Boss phải bị hạ trong 30 giây trước khi HP đội về 0.
4. **V** để treo một dòng. Các cột lần lượt là ải đang đánh, tiến độ, vàng chưa nhận, số rương chưa nhận và thời gian từ lần nhận gần nhất. **Q** hoặc **Z** lưu và thoát. Mở bằng lệnh cũ để tính thời gian vắng mặt, tối đa 12 giờ mỗi lần, có thể nâng tới 24 giờ. Không cần giữ máy thức.
5. **C → Enter** nhận toàn bộ, sau đó **3 → E → S** để mở hết, mặc đồ mạnh nhất và phân giải đồ yếu. **R** nâng rune bằng bụi.

## Đội hình và trang bị

Ba tướng ra trận có HP riêng, hồi đầy sau từng trận. Bram đỡ đòn và giảm sát thương, Iris chuyên boss, Sora dọn đàn quái, Elin hồi máu. Trong H chọn tướng rồi nhấn 1, 2 hoặc 3 để đổi vào vị trí tương ứng. Khi đội không trụ được, thử thay Sora bằng Elin.

Mỗi món dành cho một tướng. Vũ khí cộng ATK, áo cộng HP và nhẫn tăng ATK theo phần trăm. Trong **G**, dấu ↑ là món tốt hơn đồ đang mặc. Enter mặc thủ công, E chọn món mạnh nhất cho từng vị trí kể cả tướng dự bị. S phân giải vĩnh viễn đồ yếu hoặc ngang chỉ số, giữ đồ có thể nâng và mọi món từ Huyền thoại trở lên. Trong R nhấn D để bật hoặc tắt tự phân giải khi mở rương. Cấp rương được xác định khi nhặt.

## Tự động chiến đấu

- **B** thử ngay boss chưa vượt. **A** bật hoặc tắt tự vượt. Thua sẽ quay lại farm cho đến khi bạn nâng cấp, thay đội hoặc thử lại.
- **F** chọn ưu tiên vàng, EXP, rương, cân bằng hoặc ải cao nhất. Máy chọn trong các ải có thể đánh thắng quái thường. Số liệu mỗi phút là ước tính cho quái thường. **L** xem nhật ký.
- **Tab** chuyển trang, **?** mở hướng dẫn, **Esc** trở về. Phím mũi tên để chọn.
- Cửa sổ từ 40 × 5 dùng được menu. Khuyến nghị 72 × 21 để xem đội hình và so đồ. Từ 12 dòng sẽ có hoạt cảnh ASCII. Dưới 5 dòng chỉ hiện trạng thái, cần kéo cao để quản lý.

Save tự động sau thao tác, mỗi 10 giây và khi thoát tại `~/.eclipse-idle/party.json`. Muốn tạo đội riêng chạy `AFK_HOME=~/.afk-second afk`. Không mở đồng thời hai cửa sổ dùng chung save.

Chạy kiểm thử với Python 3.11 trở lên bằng `python3 -m unittest -v`.

## Bản 0.2

- Mỗi đợt có 3–8 quái, HP riêng. Chỉ khi thắng đợt mới cộng số quái hạ và thưởng. Boss có hai giai đoạn. Dưới nửa HP boss đánh nhanh hơn và có thể đánh cả đội.
- Mỗi tướng có HP, mana, nhịp đánh và hồi chiêu riêng. Đội hồi đầy khi vào trận mới. Đồ và tướng mới áp dụng từ trận tiếp theo. Chấm than là chí mạng, dấu cộng là hồi máu, MISS là né.
- Trong H, chọn tướng rồi D. Dùng ← → để xem từng món và các chỉ số tổng. D để về đội. Trong G, ↑ ↓ để so đồ và Enter để mặc. Điểm so sánh và E dùng ước tính cân bằng sát thương với khả năng sống sót. DPS cơ bản tính tốc độ, chí mạng và Dư âm, chưa tính kỹ năng hay hệ số riêng theo loại quái.
- Thường có 0 dòng phụ, Tốt 1, Hiếm 2, Sử thi 3, Huyền thoại và Thần thoại 4. Mỗi món không lặp dòng. Từ Sử thi có thể ra ★ bằng 1,5 lần mức tối đa, làm tròn số nguyên. Từ Huyền thoại có thêm một nội tại. Nội tại trùng tên không cộng dồn.
- Tự phân giải chỉ lọc đồ mới mở. Màn hình kết quả vẫn liệt kê tất cả món đã mở. S trong kho phân giải toàn bộ đồ có điểm không cao hơn món đang mặc, giữ từ Huyền thoại trở lên.
- Khi chuyển từ bản 0.1, game sao lưu bản gốc vào party-v1.json cạnh file save. Giữ chỉ số chính, thêm dòng phụ theo phẩm chất. Trận dở bắt đầu lại, bộ đếm đợt trước boss về 0. Ải đã thắng, số quái đã hạ và phần thưởng chờ nhận được giữ lại.

## Bản 0.3

LC là lực chiến ước tính theo sát thương và khả năng sống sót. Tổng LC chỉ cộng ba tướng được chọn. LC không bảo đảm thắng mọi trận. Trong G, mỗi món có mức thay đổi LC của tướng và của đội. Đổi đồ giữa trận sẽ cập nhật LC đội đã chọn ngay, chỉ số chiến đấu đổi từ trận sau.

Giao diện rộng từ 72 × 20. Nhấn M để mở hoạt động, ↑↓ chọn, Enter thao tác, M về danh mục, Esc trở về trận.

| Hoạt động | Cách dùng |
|---|---|
| Kỹ năng | K hoặc H chọn tướng rồi K. ← → đổi tướng. Mỗi 3 cấp thêm một điểm, tối đa 8. Mốc 3 và 5 mở nội tại. Hoàn điểm miễn phí. |
| Rèn | ← → chọn tướng, ↑↓ chọn ô, 30 bụi để rèn món từ Sử thi. |
| Giả kim | Ghép 5 rương cùng phẩm chất thành 1 rương bậc cao hơn. |
| Thú | Dùng bụi nhận hoặc nâng thú đến cấp 10. Chọn lại thú đã sở hữu miễn phí. |
| Viễn chinh | Cử tướng dự bị trong 5, 30 hoặc 120 phút. Quay lại mục này để nhận thưởng và đưa tướng về. |
| Boss ngày | Đánh nhanh, thắng nhận thưởng một lần theo ngày trên máy. |
| Tháp | Đánh nhanh từng tầng, tăng độ khó sau tầng 100. |
| Bộ sưu tập | Mỗi 3 món khác tên tăng 2% vàng. Mở thêm Kael, Nox, Runa, Mira khi qua ải 5, 15, 30, 50. |
| Chuyển sinh | Từ ải 20, mỗi 20 ải trọn vẹn nhận 1 hồn. Mỗi hồn cộng 5% ATK, HP và vàng. Cấp, điểm kỹ năng, ải, vàng và EXP trở về ban đầu. Kể cả vàng và EXP chưa nhận. Giữ tướng, trang bị, rương, bộ sưu tập, rune, bụi, thú và tháp. Cần chọn xác nhận rồi Enter. |

Bản sao save cũ nằm ở party-v2.json trong thư mục save khi nâng từ 0.2. Mỗi lần chuyển sinh có bản sao before-rebirth-N.json riêng.

## Bản 1.0

**Thử ngay** · M → Chuyên môn → dùng ← → chọn Sora → chọn Băng. Sau khi cô đóng băng mục tiêu, Bram hoặc Iris có thể phá băng gây 2,5 lần sát thương. Mỗi tướng có ba chuyên môn. Sau khi mở ở cấp 3, 6 và 9, đổi miễn phí và áp dụng từ trận tiếp theo.

**Đồ** · Chọn món trong G hoặc H → D, nhấn U. Khóa để bảo vệ, nâng đến +30, ghép bản trùng lấy tối đa 5 sao, khảm 3 ngọc và đổi dòng phụ. Nâng sao tiêu hao bản trùng cùng tướng, ô, phẩm chất, chỉ số chính không cao hơn và chưa được bảo vệ. Từ hai món cùng bộ nhận 10% ATK, HP hoặc tốc đánh. Ba món tăng lên 22%. Đồ cũ nhận bộ khi mở U. Phân giải bằng S là vĩnh viễn. Trong M → Lọc trang bị chọn phẩm chất tối đa. Đồ mạnh hơn theo điểm ước tính, đã khóa, độc bản, đã nâng hoặc đã đổi dòng được bảo vệ.

**Đội hình** · Trong M → Đội hình lưu, lưu đội farm, boss, vàng hoặc tháp. Bật tự đổi để dùng theo hoạt động. Bộ lưu giữ vị trí, kỹ năng, chuyên môn và thú. Mỗi tướng dùng trang bị hiện tại. Nếu có tướng đang viễn chinh, game dùng đội chính.

**Sau ải 100** · M → Độ khó. Hard đánh vào hàng sau, Nightmare giảm hồi máu, Hell giảm sát thương đòn không chí mạng, Abyss tăng tốc boss và lặp 100 ải với độ khó tăng dần. Có thể trở lại các chế độ đã mở. Chuyển sinh đặt lại mốc từng độ khó và đội hình lưu, giữ quyền mở độ khó và chuyên môn.

**Thử thách** · M → Boss Rush đánh 5 boss, Di tích cổ chọn buff qua 5 phòng, Đấu gương gặp bản sao, Boss tuần và Kho báu nhận thưởng theo lịch của máy. Đây là các trận giải nhanh. Tháp thay đổi hiệu ứng theo tầng. Sổ quái cộng 1% EXP cho mỗi vùng đạt 100 mạng. Chọn danh hiệu đã mở để hiện trong màn hình rộng.

**Thống kê** · M → Thống kê 30 phút hoặc `afk stats`. Chỉ tổng hợp trận chiến dịch đã kết thúc, theo tối đa 30 nhóm phút. Phím V thu gọn. Chạy `afk --minimal` nếu chỉ cần ải, vàng chờ nhận và số rương.

**Hardcore** · `afk --hardcore` tạo save riêng trong thư mục hardcore. Thua quái hoặc boss chiến dịch sẽ dừng đội đó vĩnh viễn. Chọn AFK_HOME mới để chơi lại. Nên tắt tự vượt bằng A nếu muốn tự cân nhắc khi nào đánh boss.

**Sao lưu** · Thoát bằng Q trước khi chạy `afk backup`. Khôi phục bằng `afk restore /đường/dẫn/bản-sao.json --yes`. Game ghi thêm một bản sao trước khi khôi phục. Giữ nguyên cùng cấu hình mod khi khôi phục.


## Bản 1.1

- Đánh thắng mỗi đợt hoặc boss chiến dịch, từng tướng trong đội thực chiến nhận 100% EXP, từng tướng dự bị đã mở nhận 30%. Phần lẻ được giữ. Đóng game vẫn tự lên cấp, không cần nhấn C. EXP chung vẫn nhận qua C và dùng cùng vàng trong H. Nâng thủ công giữ lại điểm EXP cá nhân đang tích.
- H hiện thanh EXP, cấp và mốc mở chuyên môn tiếp theo. M → Chuyên môn để chọn nhánh ở cấp 3, 6 và 9. Giữ các nhánh đã mở sau chuyển sinh, reset cấp và EXP cá nhân. Tướng đang mặc đồ cao cấp vẫn dùng được món đó sau khi tháo và mặc lại.
- Cấp đồ từ rương dao động ±3 so với cấp gốc, tối thiểu 1. Rương thường cấp 1 luôn cho đồ cấp 1. Đồ trực tiếp từ boss và rương boss mới có 20% cơ hội vượt cấp gốc 5 cấp. Đồ rèn vẫn theo cấp ải. Rương cũ không lưu nguồn boss nên dùng quy tắc thường.
- Món có × cần tướng đạt cấp bằng cấp đồ. Tự mặc bỏ qua và phân giải giữ lại món chưa đủ cấp. ↑ là món mặc được và tăng điểm đánh giá. Ở màn hình mở rương, G tìm đúng món trong túi, D đổi giữa so sánh và chi tiết. ↑↓ chọn món, ←→ chuyển trang nếu có. Mở cửa sổ từ 82 cột để thấy danh sách và bảng so sánh cạnh nhau.
