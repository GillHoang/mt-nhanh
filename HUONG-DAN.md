# MT Nhanh

Tác giả: **GillHoang (Hoàng Hải Anh)**. Báo lỗi: [Facebook](https://www.facebook.com/gdtamduc.gillhoang), gửi kèm file Word bị lỗi và ảnh chụp thông báo.

## Cài

Chạy `MT-Nhanh-Setup-v2026.12.7.exe`, để nguyên dấu tích **Cài tiếng Việt cho MathType**, bấm **Cài đặt**. Cài cho riêng người dùng, không cần quyền quản trị. Đóng hết Word rồi mở lại. Chưa thấy nút thì có Word chạy ngầm: khởi động lại máy.

Gỡ: Settings > Apps > MT Nhanh > Uninstall. File Word và bản sao lưu được giữ nguyên.

## Cập nhật

Mở **MT Nhanh** ở Desktop. Có bản mới thì hiện cửa sổ hỏi: đóng hết Word rồi bấm **Cập nhật ngay** (bấm **Để sau** thì nút **Cập nhật** vẫn nằm sẵn ở phía trên), chương trình tự tải, tự cài và mở lại. Khi sửa công thức trong Word, mỗi bản mới được nhắc một lần. Không có mạng thì chương trình vẫn dùng bình thường.

Bản 2026.12.4 trở về trước chưa có nút này: tải và chạy bộ cài mới một lần, từ đó về sau chỉ cần bấm nút.

## Bấm trong Word

Mở file, bấm **Chuẩn Euclid 12** ở cuối thẻ Home. Word tự lưu, đóng, sao lưu, sửa rồi mở lại file ở gần chỗ cũ. Không Ctrl+Z quay lại được, muốn bản cũ thì lấy trong `Sao lưu MathType`. File phải là `.docx` đã lưu trên máy (không phải OneDrive/SharePoint).

Xong thì hiện cửa sổ kết quả: mất bao nhiêu giây (từ lúc bấm đến lúc file mở lại), bao nhiêu công thức, bao nhiêu ký tự (tính cả dấu cách, không tính công thức và đầu trang, chân trang) và những chỗ cần xem lại.

Ngoặc gõ trần `( )`, `[ ]`, `{ }`, nửa khoảng `[a;b)`, `(a;b]` và `|x|` trong công thức tự thành khuôn ngoặc MathType, cao theo nội dung. Ngoặc gõ ngoài công thức (chữ Word) thì giữ nguyên.

## Đổi màu, cỡ chữ công thức

Bôi đen cả chữ lẫn công thức, đổi màu hoặc cỡ chữ của Word như bình thường, rồi bấm **Theo màu, cỡ chữ** (cạnh nút Chuẩn Euclid 12). Nút này áp dụng cho cả file: mọi công thức lấy màu và cỡ chữ đang đặt ở chỗ của nó. Muốn về như cũ thì đặt lại chữ đen, cỡ 12 rồi bấm lần nữa. Công thức có nhiều màu sẵn (`\textcolor{red}{x}+y`) giữ nguyên màu.

## Công thức quá dài

Công thức dài hơn dòng (hoặc hơn ô bảng) được liệt kê kèm vài chữ đứng gần để tìm. Chương trình không tự ngắt: hãy tách làm hai công thức hoặc xuống dòng.

## Tiếng Việt trong công thức

Gõ Unikey Unicode bình thường ngay trong `$...$`, rồi bấm **Chuẩn Euclid 12**: `$x=1 hoặc x=2$`, `$V_{chóp}$`, `\begin{cases} x^2 & nếu x\ge 0 \\ ... \end{cases}`.

- Từ có dấu và các từ không dấu đứng cạnh nó ("không gian mẫu") tự thành chữ. Cụm không có dấu nào ("khi", "hay") thì gõ `\text{ khi }`.
- Chữ hiện bằng Palatino Linotype có sẵn trong Windows, nên máy không cài MT Nhanh vẫn xem và in đúng.
- Gõ chữ Việt thẳng vào cửa sổ MathType vẫn không được. Mở công thức ra sửa phần toán thì được; sửa xong bấm lại **Chuẩn Euclid 12**.
- Máy không cài tiếng Việt: công thức có chữ Việt được giữ nguyên và báo ra.

## Dấu $ chỉ tiền

`100$ hoặc 200$`, `$5 và $7` được hiểu là tiền và giữ nguyên. Công thức đứng cạnh vẫn nhận: `Vé 20$; tính $x^2$`.

## Sửa nhiều file một lúc

1. Mở `MT-Nhanh.exe`, kéo file `.docx` hoặc cả thư mục vào (hoặc bấm **Thêm file...**).
2. Bấm **Sửa**. Mọi công thức ra MathType, font Euclid 12, sửa thẳng vào file đó.

- Bản gốc được chép vào thư mục `Sao lưu MathType` nằm cạnh file, tên kèm ngày giờ, trước khi sửa. Không sao lưu được thì không sửa.
- File đang mở thì báo lỗi, không đụng tới. Đóng file rồi bấm **Sửa** lại, chương trình chỉ làm file chưa xong.
- Màu xanh: xong. Màu cam: có công thức giữ nguyên hoặc bị tràn lề, bấm vào để xem. Màu đỏ: chưa sửa được.
- Muốn lấy lại bản cũ: bấm **Mở bản sao lưu**.

Tự nhận trong cùng một file: TeX (`$..$`, `$$..$$`, `\(..\)`, `\[..\]`), Equation của Word (Mathpix, web), Equation Editor 3.0, MathType khác font.

- Cần MathType 7 cài trên máy. Cài chỗ khác thì đặt biến `MATHTYPE_DIR`.
- Công thức không đọc được sẽ giữ nguyên và được liệt kê trong ô chi tiết.
- Công thức đã vẽ được nhớ ở `%LOCALAPPDATA%\MTNhanh`; xoá thư mục đó thì lần sau vẽ lại từ đầu.
- Không chạy song song nhiều lệnh MathType: MathType dùng chung vùng nhớ, ảnh sẽ bị lẫn. Chương trình tự xếp hàng.
- Dòng lệnh: `--sua file.docx` sửa thẳng có sao lưu, `--sua --theo file.docx` công thức theo màu, cỡ chữ Word, `--moi file.docx` ghi ra `_MathType.docx`, `file.docx --ra ketqua.docx` ghi ra file khác.
- Mỗi lần gọi, MathType tốn thời gian gần như cố định dù công thức ngắn hay dài. Chương trình xếp 40 công thức vào một lần gọi rồi cắt ra; không khớp thì tự chia nhỏ hoặc vẽ lẻ.
- Kiểm khi sửa mã: `cargo test --release` (không cần MathType), và `mt-nhanh --soat file.docx` so từng công thức vẽ gộp với vẽ lẻ, phải ra `khác 0`.
- Tiếng Việt: `src/viet.rs`. MathType chỉ vẽ được bảng mã Tây Âu, nên mỗi chữ Việt nằm ở một ô của font riêng MTNhanhViet / MTNhanhHoa (dựng từ STIX, giấy phép SIL OFL, độ rộng theo Palatino); ảnh trong Word được đổi sang Palatino Linotype. `khuon/tao-font-viet.py` sinh font và `src/bangviet.rs`. Sửa độ rộng thì phải đổi tên font, vì MathType đang mở còn nhớ độ rộng cũ. Cài im lặng không kèm tiếng Việt: `--cai --im --khong-viet`.
- Cập nhật: `src/capnhat.rs` hỏi bản phát hành mới nhất trên GitHub (tag `v<bản>`, đính kèm đúng một file `.exe`), không gửi thông tin nào của người dùng, và chỉ chạy file khi mã SHA-256 khớp với mã GitHub công bố.
- Ngoặc và màu sửa ngay trên mã MTEF: `src/ngoac.rs`. Màu, cỡ chữ, độ rộng dòng của Word: `src/kieu.rs`. Khuôn `\iint`, `\oint` và `\bigcup` không cận làm MT6.dll sập, đừng thêm.
- Biên dịch lại: `cargo build --release`. Bộ cài chính là file exe đó đổi tên thành `MT-Nhanh-Setup-v<bản>.exe`. Đổi số bản ở `Cargo.toml` và `khuon/app.rc` (dịch lại bằng `rc /fo app.res app.rc`).
