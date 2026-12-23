# Mọi người đều có thể trở thành nhà thiết kế

Bản định hướng của nhánh vansyson1308/formfabric. Viết ngày 23/12/2026, dựa trên code của v0.66.0.

## Người dùng đích

Người có ý tưởng về một chiếc áo nhưng chưa bao giờ làm rập. Họ biết mình muốn "áo dài tay loe, cổ tròn, màu đỏ". Họ không biết nách áo sâu bao nhiêu, vòng gấu rộng bao nhiêu thì bước được.

Thợ rập vẫn dùng được mọi thứ đang có. Phần mới đứng trước, không thay thế phần cũ.

## Người mới đang kẹt ở đâu

| Bước | Chuyện xảy ra ở v0.66.0 | Ở đâu trong code |
| --- | --- | --- |
| Mở app | Màn hình đầu mời "bắt đầu từ rập của bạn". Người mới chưa có rập. | `frontend/src/shell/home/index.ts`, khối `cv-home-hero` |
| Chọn món đồ | 52 món trong trợ lý, nhưng nút "Draft into garment" chỉ đặt các hình chữ nhật bao quanh từng mảnh: không có dáng, không có đường may, không mặc lên người được. | `draft_rects` trong `python/formfabric/assist/patterns.py`, `draft` trong `frontend/src/workspace/assist/drawer.ts` |
| Gõ tiếng Việt | "áo dài" bị cắt thành `o`, `d`, `i` nên không tìm ra gì. | `words` trong `python/formfabric/assist/common.py` |
| Sửa theo ý mình | Chỉ có 5 mẫu cố định. Muốn dài hơn hay đổi cổ thì phải kéo từng điểm trên rập và tự giữ các cạnh may khớp nhau. | `NAMES` trong `native/crates/ffb-commands/src/sample_cmds.rs` |
| Biết mình làm đúng hay sai | App báo số đo và bản đồ căng, không nói "chiếc váy này không bước được". | `viz_cmds`, `seam-check.ts` |
| Mang đi may | Bản vẽ kỹ thuật là một tờ liền, không chừa đường may, chữ có dấu thành dấu `?`. Không in được bằng máy in A4. | `panel_drawing`, `pdf_text` trong `viz_cmds` |

## Hướng: thiết kế bằng lựa chọn

Người dùng nói hoặc chọn điều họ muốn. App lo phần rập, đường may và phần "có mặc được không".

Bốn nguyên tắc:

1. **Nói bằng lời thường.** Các nút chỉnh là độ dài, độ ôm, kiểu cổ, tay áo, độ xoè. Không có thuật ngữ rập ở lớp đầu tiên.
2. **Không có kết quả hỏng.** Mỗi lựa chọn đều ra một món đồ đã ráp đường may và mặc được. Khi ý muốn trái với cơ thể, app sửa phần nhỏ nhất rồi nói rõ đã sửa gì và vì sao.
3. **Chọn trước, vẽ sau.** Người mới nhận xét giỏi hơn vẽ. App đưa ra nhiều ý khác nhau để chọn, rồi mới chỉnh.
4. **Kết thúc bằng đồ thật.** Một thiết kế phải ra được bộ rập in tại nhà, có hướng dẫn may.

## Các nâng cấp, theo thứ tự làm

| Thứ tự | Nâng cấp | Vì sao trước | Phần khó sao chép |
| --- | --- | --- | --- |
| 1 | **Lõi thiết kế** (`ffb-design`): món đồ mô tả bằng vài nút chỉnh, bộ luật mặc được, tự sửa, đọc yêu cầu tiếng Việt và tiếng Anh, gợi ý nhiều ý khác nhau, hình phác | Mọi phần sau đều dựa vào nó | Bộ luật nối cơ thể, bước đi, độ co giãn của vải với hình dạng món đồ, kèm cách sửa ít nhất |
| 2 | **Từ thiết kế ra rập**: vẽ rập theo số đo người mẫu, ráp đường may, mặc lên người. Có áo dài. | Biến lựa chọn thành món đồ thật trong app | Rập áo dài có tham số, chạy được trên cơ thể bất kỳ |
| 3 | **Màn hình Thiết kế**: mở app là làm được ngay, không cần rập | Người mới chỉ thấy phần này | Ý tưởng, hình phác và mẫu 3D cùng một nguồn |
| 4 | **Bộ rập in tại nhà**: A4 ghép tờ hoặc khổ lớn, đúng tỉ lệ, có đường may, dấu khớp và hướng dẫn tiếng Việt | Nối từ màn hình ra vải | Hướng dẫn sinh từ chính các đường may của món đồ |
| 5 | **Nhiều loại đồ**: 14 loại người Việt hay mặc, từ áo sơ mi, áo bà ba, hoodie, áo khoác, áo gi-lê tới váy xếp ly, váy tầng, quần lưng thun và jumpsuit | Một người cần nhiều hơn một chiếc áo dài | Phần dùng chung (cổ, mũ, bo, túi, ly, tầng nhún) có cả rập, cách mặc 3D và bước may, nên thêm loại mới chỉ là ghép lại |

## Dùng thử

1. Mở app, bấm **Bắt đầu thiết kế** ở màn hình đầu, hoặc chọn **Thiết kế trang phục** trong menu Tệp.
2. Gõ điều mình muốn, ví dụ "áo dài đỏ cổ thuyền tay loe" hay "chân váy xếp ly đen", rồi kéo vài thanh trượt cho vừa ý.
3. Bấm **Mặc thử lên người mẫu** để xem trên người mẫu 3D.
4. Mở **In rập để tự may**, điền chiều cao, ngực, eo, hông rồi lưu file PDF. In khổ A4 ở tỉ lệ 100%.

Trợ lý AI và Python đi cùng một đường: `design_read`, `design_preview`, `design_ideas`, `design_make`, `design_print`.

## Không làm

- Không bật hai tuỳ chọn còn vướng quyền thương mại hoặc bằng sáng chế: bộ tính vải NeDO và phần chỉnh dáng kiểu SMPL.
- Không dùng dịch vụ AI trả tiền trong phần lõi. Đọc yêu cầu và gợi ý chạy ngay trên máy, không cần mạng.
- Không bỏ hay đổi công cụ rập hiện có.

## Biết là thành công khi nào

- Người chưa từng làm rập có món đồ đầu tiên mặc trên người mẫu mà không mở công cụ vẽ.
- Mọi tổ hợp nút chỉnh đều ra rập khép kín, đường may khớp và qua hết luật mặc được. Điều này máy kiểm được, và có kiểm tra tự động.
- Rập in ra đo bằng thước đúng 5 cm ở ô kiểm tra.

Độ giống giữa áo ảo và áo may thật chưa được đo. Việc đó cần may một chiếc thật.
