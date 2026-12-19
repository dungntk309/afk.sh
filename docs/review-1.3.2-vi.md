# AFK.sh 1.3.2 · Review trải nghiệm chơi

**Ưu tiên bảo vệ tài nguyên, sau đó nâng chất lượng cảnh chiến đấu.** Luồng I → 3 → E → Esc → H → K → M chạy được. Khi đã quen phím, người chơi vào trận và mặc đồ nhanh. Điểm khó là dự đoán phím nào sẽ tiêu tài nguyên và hiểu lần nâng tiếp theo cần gì.

## Lỗi và cách kiểm tra lại

Các trường hợp dưới dùng hồ sơ thử. P1 là thao tác ngoài ý muốn làm mất tài nguyên. P2 ảnh hưởng đến tiến trình, điều hướng hoặc hiển thị.

| Mức | Cách tái hiện và kết quả | Tiêu chí sau khi sửa |
|---|---|---|
| P1 | Bram có 120 bụi, K → ↑ từ dòng đầu đến Hoàn toàn bộ điểm → L hoặc 1. Còn 60 bụi, bộ kỹ năng rỗng. Đã thử bằng 15 lần ↓. Xem ui.py:890 và progress.py:1364. | L và 1–4 chỉ xử lý dòng chiêu. Enter ở dòng hoàn điểm hiện tên tướng, chi phí, số dư và xác nhận. Esc giữ nguyên bộ chiêu. |
| P1 | 96×24, mở Thú, chọn Cáo lửa chưa có. Click cột 55 dòng 3 trong khung bên phải. Bụi giảm 120 → 116 và Cáo lửa đi theo đội. ui.py:134 xét dòng mà bỏ qua cột ở trang này. | Click chân dung không mua hay nâng cấp. Chỉ vùng hành động có giá mới chi bụi. Thử cả thú đã sở hữu. |
| P2 | K ở 96×24, từ Địa chấn click vào Da thép (cột 8 dòng 10). Bấm 1 vẫn nhận thông báo của Địa chấn. Dòng tiêu đề Nội tại ngắt phép đếm của ui.pick. | Dùng chỉ mục thật từ skill_page cho từng dòng. Chọn đúng khi đi qua tiêu đề và khoảng trống. |
| P2 | Kỷ lục 0, có bụi, M → Album → Thú → Enter để vào rồi nhận Cáo lửa. Menu chính yêu cầu qua ải 10. Xem progress.py:865 và onboard.py:OPEN_AT. | Nếu giữ mốc 10, cho xem trước và chặn giao dịch từ mọi đường vào. Nếu chủ ý mở sớm, đồng bộ menu và hướng dẫn. |
| P2 | Chọn Cáo lửa Lv1. 96×24 gọi pet_look, 100×32 và 112×34 chuyển qua bigscene.scene không vẽ thú. | Cả hai cảnh đều có thú, đúng dạng trước và sau tiến hóa. Không che HP và số sát thương khi đủ ba tướng. |
| P2 | 72×19, danh sách pet chỉ hiện “4”, dòng chọn ghi “Enter để nhận”. Tủ đồ cắt “chưa có” và nguồn nhận skin. Xem showcase.py:618. | Ưu tiên dòng hành động cố định chứa đủ giá, đơn vị và số dư. Rút gọn tên hoặc chuyển nguồn nhận xuống dòng kế. |
| P2 | Tướng mới Lv1, Địa chấn 1/1 ghi “đột phá để mở thêm”. kits.cap tăng lên 2 ở cấp tướng 10. | Ghi “Bram Lv10 → Địa chấn tối đa Lv2”. Phân biệt điều kiện cấp tướng, cấp chiêu và trùng sinh. |

## Ba thay đổi đáng làm trước khi thêm nội dung

1. **Cho chọn nhánh trước khi trả ngọc.** Với Địa chấn Lv10 chưa chọn hệ, bấm 2 ba lần được Lửa → Băng → Sét, ngọc 3 → 2 → 1. Đây là hệ quả của việc chọn tuần tự và thu phí mỗi lần đổi. Cho phím 2 mở danh sách, ← → xem trước, Enter chốt. Chọn thẳng Sét lần đầu miễn phí. Đổi sau đó hiển thị phí 1 ngọc trước khi xác nhận.
2. **Làm trận đánh dễ đọc ở cả hai kích thước.** Giữ nét ký tự và màu nhận diện tướng. Ở 96×24 thêm vệt địa hình tối dưới chân, một dấu hiệu riêng mỗi vùng và tên chiêu ngắn khi tung. Ở 100×32 trở lên cho pet đứng cạnh hàng sau, boss có dấu báo trước khi ra chiêu, số sát thương hiện sau va chạm. Tách ba nhịp lấy đà, trúng đòn, tan hiệu ứng trong 0,7 giây hiện có. Khi nhiều chiêu trùng nhau, ưu tiên mục tiêu, sát thương và trạng thái. Giữ nguyên tốc độ mô phỏng. Cho --no-animation áp dụng cả chân dung và vòng quay.
3. **Gắn tủ đồ với trận đánh.** Cho xem trước skin trong cảnh chiến đấu nhỏ và lớn, so với đồ đang mặc. Hiện nguồn nhận, phần còn thiếu và chênh lệch chỉ số. Với pet, cho xem trước dạng Lv10 và tổng chỉ số đội sau khi đổi thú. Chỉ phát hiệu ứng ăn mừng khi nhận lần đầu hoặc tiến hóa.

Ví dụ dòng hành động theo lựa chọn, dùng được cả khi cửa sổ hẹp

    Cáo lửa · Chưa sở hữu                  Bụi 120 → 116
    [Enter] Nhận & đồng hành · 4 bụi       [Esc] Trở về

    Địa chấn · Nhánh Lv10                  Chưa chọn hệ
    ○ Lửa     ○ Băng     ● Sét             Làm choáng
    [← →] Xem trước  [Enter] Chọn miễn phí  [Esc] Hủy

## Phạm vi

Python 3.14.7, 161 kiểm thử unittest đều qua. Kiểm tra thêm bằng cách đưa phím và tọa độ chuột vào ui.loop, dựng panel, đối chiếu mã render và khung hình demo. Dùng AFK_HOME tạm. Chưa đo độ mượt trên terminal thật, chưa chơi xuyên suốt endgame hay kiểm thử với người chơi mới. Các đề xuất thẩm mỹ là nhận định thiết kế.
