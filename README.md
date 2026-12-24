# TDE Tools

*(trước đây tên là MT Nhanh)*

Đưa mọi công thức trong file Word (`$TeX$`, Equation của Word, Equation Editor 3.0, MathType khác font) về **MathType, font Euclid 12**, chỉ bằng một nút bấm. Gõ được **tiếng Việt có dấu** ngay trong công thức, điều MathType vốn không làm được.

| Gõ trong Word | Kết quả |
|---|---|
| `$x=1 hoặc x=2$` | chữ "hoặc" đứng, đủ dấu, nằm trong công thức |
| `$V_{chóp}=\frac{1}{3}S_{đáy}.h$` | chữ Việt ở chỉ số dưới |
| `$f(x)=\begin{cases} x^2 & nếu x\ge 0 \\ -x & nếu x<0 \end{cases}$` | chữ Việt trong hệ |

## Cần có

- Windows, Microsoft Word
- **MathType 7** có bản quyền, cài sẵn trên máy. Chương trình gọi `MT6.dll` của MathType để vẽ, không kèm theo thành phần nào của MathType.

## Cài và dùng

Tải `TDE-Tools-Setup-v….exe` ở mục **Releases**, đóng hết Word rồi chạy. Trong Word: lưu file, bấm **Chuẩn Euclid 12** ở cuối thẻ Home. Chi tiết: [HUONG-DAN.md](HUONG-DAN.md).

Ngoài ra:

- Nút **Format**: từ file chỉ có câu hỏi (`Câu 1: [TN] ...`, `[DS]`, `[TLN]`, `[TL]`) xếp thành file đúng form Tâm Đức, công thức MathType luôn.
- Nút **Đánh dấu nguồn**: ghi nguồn đề, ví dụ **(GK2 25-26 THPT Duy Tân)**, vào đầu mỗi câu, tên lấy theo tên file; chọn một nguồn trong danh sách để đổi hoặc xoá hàng loạt.
- Ngoặc gõ trần `( )`, `[ ]`, `|x|` tự thành khuôn ngoặc MathType, cao theo nội dung.
- Nút **Theo màu, cỡ chữ**: công thức lấy màu và cỡ chữ đang đặt trong Word.
- Báo công thức dài hơn dòng hoặc hơn ô bảng.
- Có bản mới thì hiện nút **Cập nhật** trong cửa sổ TDE Tools. Chương trình chỉ hỏi GitHub số bản mới nhất, không gửi thông tin của bạn.

Bộ cài chưa có chữ ký số nên Windows SmartScreen có thể cảnh báo.

## Tự biên dịch

Cần Rust (MSVC):

```
cargo build --release
```

File `target/release/mt-nhanh.exe` là chương trình; đổi tên thành `TDE-Tools-Setup-v<bản>.exe` thì nó là bộ cài.

## Tiếng Việt hoạt động thế nào

MathType chỉ vẽ được bảng mã Tây Âu nên `ế`, `ộ`, `ữ`… thành `?`. TDE Tools đặt mỗi chữ Việt vào một ô của hai font riêng (MTNhanhViet, MTNhanhHoa) để MathType dàn trang, rồi đổi ảnh trong Word sang Palatino Linotype có sẵn của Windows. Nhờ vậy máy không cài TDE Tools vẫn xem và in đúng. Xem `src/viet.rs`.

## Tác giả và báo lỗi

**GillHoang (Hoàng Hải Anh)**

Gặp lỗi, liên hệ qua Facebook: https://www.facebook.com/gdtamduc.gillhoang. Nên gửi kèm file Word bị lỗi và ảnh chụp thông báo.

## Giấy phép

Mã nguồn: [GPL-3.0](LICENSE). Bạn được dùng, sửa và phát hành lại; bản sửa đem phát hành cũng phải mở mã theo GPL-3.0.

Font `khuon/viet0.ttf`, `khuon/viet1.ttf` dựng từ STIX Fonts, theo SIL Open Font License 1.1: [khuon/viet-OFL.txt](khuon/viet-OFL.txt).

File mẫu `khuon/form.docx` (logo, băng tên, khung) là của Hệ Thống Giáo Dục Tâm Đức, không thuộc GPL-3.0. Muốn dùng form riêng thì thay file này rồi biên dịch lại.

MathType là nhãn hiệu của Wiris / Design Science; Word là nhãn hiệu của Microsoft. Dự án này không liên kết với các hãng trên.
