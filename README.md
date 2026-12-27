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

- Nút **Format**: từ file chỉ có câu hỏi (`Câu 1: [TN] ...`, `[DS]`, `[TLN]`, `[TL]`) xếp thành file theo một trong ba mẫu của Tâm Đức (Soạn sách, Form Tâm Đức, Đề ôn), công thức MathType luôn.
- Nút **Đánh dấu nguồn**: ghi nguồn đề, ví dụ **(GK2 25-26 THPT Duy Tân)**, vào đầu mỗi câu, tên lấy theo tên file; chọn một nguồn trong danh sách để đổi hoặc xoá hàng loạt.
- Ngoặc gõ trần `( )`, `[ ]`, `|x|` tự thành khuôn ngoặc MathType, cao theo nội dung.
- Nút **Theo màu, cỡ chữ**: công thức lấy màu và cỡ chữ đang đặt trong Word.
- Báo công thức dài hơn dòng hoặc hơn ô bảng.
- **Hàng đợi nhiều file**: bấm **Sửa** chạy lần lượt, hiện `Đang sửa file 3/10` và tiến độ công thức; chuột phải / menu ba chấm có **Tạm dừng sau file này** / **Tiếp tục** / **Dừng hẳn** (nút chính là **Dừng** khi đang chạy, **Tiếp tục** khi tạm dừng). Xong mẻ có bảng tổng kết số file xong/cần xem lại/lỗi, công thức đã sửa và thời gian.
- **Xem trước** trước khi sửa: **Xem trước nhanh** (không gọi MathType) hoặc **Xem trước đầy đủ (format)** (có gọi MathType, xếp thử thật) trong menu chuột phải / ba chấm; kết quả hiện trong ô chi tiết, không ghi file hay tạo sao lưu. Lệnh `mt-nhanh --xem-truoc`.
- **Hoàn tác** và **Mở thư mục sao lưu** trong menu chuột phải từng file: lấy lại bản trước lần sửa gần nhất; bản đang có cũng được cất lại trước khi thay.
- **Chẩn đoán lỗi**: menu ba chấm → **Xuất file chẩn đoán**, nút **Xuất file chẩn đoán** trong hộp tổng kết khi có file lỗi/cần xem lại, hoặc **Báo lỗi qua Facebook** (tự tạo file chẩn đoán và chép sẵn đường dẫn — thao tác này thay nội dung clipboard hiện tại bằng đường dẫn file). File chỉ ghi phiên bản máy, Word, MathType, bộ nhớ đệm, thống kê mẻ và nhật ký đã lọc; không chứa nội dung đề, công thức hay đường dẫn tài khoản.
- Có bản mới thì hiện nút **Cập nhật** trong cửa sổ TDE Tools. Chương trình chỉ hỏi GitHub số bản mới nhất, không gửi thông tin của bạn.

Bộ cài chưa có chữ ký số nên Windows SmartScreen có thể cảnh báo.

## Tự biên dịch

Cần Rust (MSVC):

```
cargo build --release
```

File `target/release/mt-nhanh.exe` là chương trình; đổi tên thành `TDE-Tools-Setup-v<bản>.exe` thì nó là bộ cài.

Chạy test: `cargo test --locked` (máy chưa cài phần tiếng Việt thì chạy `cargo run -- --cai-font` trước). GitHub Actions ([kiem.yml](.github/workflows/kiem.yml)) chạy lại test, clippy, build và kiểm tra lỗ hổng thư viện ở mỗi lần đẩy mã; pip trên CI dùng bộ phụ thuộc ghim SHA-256 trong `requirements-ci.txt`. Xử lý sự cố: [SU-CO.md](SU-CO.md); giấy phép asset: [NOTICE](NOTICE).

## Ký bản cập nhật

Bản đang cài chỉ nhận bản mới khi mã SHA-256 khớp **và** có chữ ký của tác giả. Thiếu khoá công khai, thiếu chữ ký hoặc sai chữ ký thì từ chối cài (fail-closed).

1. Khoá công khai nằm trong `khuon/khoa-cong.txt` (phải có ít nhất một dòng). Khoá riêng không được đưa cho ai; chỉ để trong thư mục riêng trên máy tác giả (không đồng bộ cloud, không để trong thư mục Git) và cất thêm một bản ở nơi khác vì mất nó thì không ký được bản mới. Nếu tạo lại: `mt-nhanh.exe --tao-khoa D:\cho-rieng\khoa.txt`, dán dòng khoá công khai nó in ra vào `khuon/khoa-cong.txt`.
2. Mỗi bản mới: build, đổi tên thành `TDE-Tools-Setup-v<bản>.exe`, chạy chính nó với `--ky <file khoá riêng>`, rồi đính kèm cả file `.exe` và `.exe.ky` vào bản phát hành.

## Tiếng Việt hoạt động thế nào

MathType chỉ vẽ được bảng mã Tây Âu nên `ế`, `ộ`, `ữ`… thành `?`. TDE Tools đặt mỗi chữ Việt vào một ô của hai font riêng (MTNhanhViet, MTNhanhHoa) để MathType dàn trang, rồi đổi ảnh trong Word sang Palatino Linotype có sẵn của Windows. Nhờ vậy máy không cài TDE Tools vẫn xem và in đúng. Xem `src/viet.rs`.

## Tác giả và báo lỗi

**GillHoang (Hoàng Hải Anh)**

Gặp lỗi, liên hệ qua Facebook: https://www.facebook.com/gdtamduc.gillhoang. Nên gửi kèm file Word bị lỗi và ảnh chụp thông báo.

## Giấy phép

Mã nguồn: [GPL-3.0](LICENSE). Bạn được dùng, sửa và phát hành lại; bản sửa đem phát hành cũng phải mở mã theo GPL-3.0.

Font `khuon/viet0.ttf`, `khuon/viet1.ttf` dựng từ STIX Fonts, theo SIL Open Font License 1.1: [khuon/viet-OFL.txt](khuon/viet-OFL.txt).

Font giao diện `khuon/ui.ttf`, `khuon/ui-dam.ttf` rút gọn từ Montserrat, theo SIL Open Font License 1.1: [khuon/ui-OFL.txt](khuon/ui-OFL.txt).

Font gõ thẳng trong MathType `khuon/viet2.ttf`, `khuon/viet2i.ttf`, `khuon/viet3.ttf`, `khuon/viet3i.ttf` dựng từ cmr10, cmti10 (BaKoMa Fonts Licence) và STIX: [khuon/mong-LICENSE.txt](khuon/mong-LICENSE.txt).

Các file mẫu `khuon/form*.docx` (logo, băng tên, khung) và logo, biểu tượng `khuon/logo.png`, `khuon/nut.png`, `khuon/app.ico` là của Hệ Thống Giáo Dục Tâm Đức, không thuộc GPL-3.0. Muốn dùng form riêng thì thay các file này (tách từ file Word mẫu bằng `khuon/tao-form.py`) rồi biên dịch lại.

MathType là nhãn hiệu của Wiris / Design Science; Word là nhãn hiệu của Microsoft. Dự án này không liên kết với các hãng trên.
