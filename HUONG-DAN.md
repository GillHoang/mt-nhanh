# TDE Tools

Tác giả: **GillHoang (Hoàng Hải Anh)**. Báo lỗi: [Facebook](https://www.facebook.com/gdtamduc.gillhoang), gửi kèm file Word bị lỗi, ảnh chụp thông báo và file `%LOCALAPPDATA%\MTNhanh\nhatky.txt` nếu có.

## Cài

Chạy `TDE-Tools-Setup-v2026.12.24.exe`, để nguyên dấu tích **Cài tiếng Việt cho MathType**, bấm **Cài đặt**. Cài cho riêng người dùng, không cần quyền quản trị. Đóng hết Word rồi mở lại. Chưa thấy nút thì có Word chạy ngầm: khởi động lại máy.

Gỡ: Settings > Apps > TDE Tools > Uninstall. File Word và bản sao lưu được giữ nguyên.

## Cập nhật

Mở **TDE Tools** ở Desktop. Có bản mới thì hiện cửa sổ tóm tắt bản đó có gì: đóng hết Word rồi bấm **Cập nhật ngay** (bấm **Để sau** thì nút **Cập nhật** vẫn nằm sẵn ở phía trên), chương trình tự tải, tự cài và mở lại. Khi sửa công thức trong Word, mỗi bản mới được nhắc một lần.

Máy cũ hơn bản mới nhất từ 10 bản trở lên thì phải cập nhật mới dùng tiếp được cửa sổ TDE Tools; các nút trong Word vẫn chạy nhưng lần nào cũng nhắc. Đã thử cập nhật mà không được thì có nút **Dùng tạm bản cũ**. Không có mạng thì chương trình vẫn dùng bình thường.

Bản 2026.12.4 trở về trước chưa có nút này: tải và chạy bộ cài mới một lần, từ đó về sau chỉ cần bấm nút.

## Bấm trong Word

Mở file, bấm **Chuẩn Euclid 12** ở cuối thẻ Home. Word tự lưu, đóng, sao lưu, sửa rồi mở lại file ở gần chỗ cũ. Không Ctrl+Z quay lại được, muốn bản cũ thì lấy trong `Sao lưu MathType`. File phải là `.docx` đã lưu trên máy (không phải OneDrive/SharePoint).

Xong thì hiện cửa sổ kết quả: mất bao nhiêu giây (từ lúc bấm đến lúc file mở lại), bao nhiêu công thức, bao nhiêu ký tự (tính cả dấu cách, không tính công thức và đầu trang, chân trang) và những chỗ cần xem lại.

Ngoặc gõ trần `( )`, `[ ]`, `{ }`, nửa khoảng `[a;b)`, `(a;b]` và `|x|` trong công thức tự thành khuôn ngoặc MathType, cao theo nội dung. Ngoặc gõ ngoài công thức (chữ Word) thì giữ nguyên.

Bảng TeX `\begin{tabular} ... \end{tabular}` chép từ AI hay web tự thành bảng Word: căn giữa trang, kẻ đúng theo `|` và `\hline`, nhận cả ô gộp `\multicolumn`, `\multirow`. Bảng gõ thiếu `\end{tabular}`, thiếu dấu `$` hoặc lồng trong bảng khác thì giữ nguyên và được báo.

## Format cả file theo mẫu của trung tâm

Gõ câu hỏi thô vào file Word trắng, bấm **Format** ở cuối thẻ Home rồi chọn một trong ba loại. Chương trình đổi công thức sang MathType rồi xếp mọi câu theo đúng file mẫu của loại đó.

| Loại | File mẫu | Nét riêng |
|---|---|---|
| **Soạn sách** | FORMAT-SOAN-SACH | thanh đen, `Câu 1.` gạch chân |
| **Form Tâm Đức** | Form_Tam_Duc | khổ rộng hơn, thanh đen, `Câu 1:` gạch chân |
| **Đề ôn** | FORMAT-DE-ON | thanh phần có hình, mỗi phần sang trang mới và đếm câu lại từ 1; đầu trang có tên đề và khung thông tin học sinh |

File đã Format vẫn đổi sang loại khác được, chữ, công thức, thanh đầu trang đều được chép sang. Với **Đề ôn**, gõ dòng `ĐỀ ...` ở đầu file (ví dụ `Đề ôn cuối kì 1`) để có tên đề; không có thì thanh đầu trang ghi tạm "ĐỀ ÔN TẬP" và chương trình nhắc.

Ghi thẻ ngay sau số câu:

| Gõ | Ra |
|---|---|
| `Câu 1: [TN] ...` rồi `A. ... B. ... C. ... D. ...` | trắc nghiệm, bốn phương án tự chia 1, 2 hoặc 4 dòng theo độ dài |
| `Câu 2: [DS] ...` rồi `a) ... b) ... c) ... d) ...` | đúng sai, chỉ dòng đề có nền hồng |
| `Câu 3: [TLN] ...` | trả lời ngắn, dưới mỗi câu có sẵn ô **Trả lời**; Đề ôn chừa thêm hai dòng nháp |
| `Câu 4: [TL] ...` | tự luận, mỗi ý a) b) c) một dòng; chưa có lời giải thì có sẵn khung dòng chấm |
| `Chương V: Giới hạn` ở đầu file | băng tên chương |
| `Bài 1: Luỹ thừa` ở đầu file | tên bài |
| `Phần I. ...`, hoặc dòng chỉ có `Trắc nghiệm`, `Tự luận`... | thanh tên phần, tên rút gọn như file mẫu, ví dụ **PHẦN II: ĐÚNG SAI (4 điểm)**; câu "Thí sinh trả lời..." xuống dòng dưới. Tên có chữ riêng, ví dụ `Câu vận dụng`, thì giữ nguyên |
| `[P_TN] 4 điểm`, `[P_DS]`, `[P_TLN]`, `[P_TL]` trên một dòng riêng | thanh tên phần tự viết, ví dụ **PHẦN I: TRẮC NGHIỆM (4 điểm)**, dòng dưới là "Thí sinh trả lời từ câu 1 đến câu 12." |
| `[DẠNG] Tính giới hạn`, hoặc dòng `Dạng 1: ...` | thanh đen |
| `[LT] Điều kiện của cơ số` | khung lý thuyết |

- Số câu tự đánh lại. Gõ lại `Câu 1` thì đếm lại từ 1.
- Thẻ phần `[P_...]`: số La Mã tự đánh theo thứ tự, số câu lấy theo số câu thật trong phần. Không ghi điểm thì bỏ trống phần đó; gõ tên khác sau thẻ, ví dụ `[P_TN] Câu vận dụng`, thì dùng tên đó. Câu dưới thẻ không cần ghi `[TN]`, `[DS]`... nữa.
- Thêm hoặc bớt câu rồi bấm **Format** lại thì "từ câu ... đến câu ..." trong tiêu đề phần tự sửa theo, kể cả tiêu đề gõ tay.
- Không ghi thẻ thì chương trình tự đoán theo tên phần và nội dung, rồi báo có bao nhiêu câu phải đoán.
- Trang cuối có sẵn khung **Trả lời**, bảng dòng chấm, khung thông tin học sinh. Copy vào câu nào cần rồi xoá trang đó trước khi in. Riêng ô **Trả lời** được thêm sẵn dưới mỗi câu trả lời ngắn (câu đã có dòng "Trả lời" thì giữ nguyên).
- Bảng số liệu có một khung chung cho cả ba loại: viền đen mảnh, ô tiêu đề nền hồng. Viền màu, viền dày, màu nền của file gốc được bỏ; bảng cố ý không kẻ viền thì không thêm viền.
- Bảng số liệu trong câu hỏi (cả bốn loại câu, kể cả lời giải) theo file ĐỊNH DẠNG BẢNG: cột đầu canh trái, in đậm, nền hồng, các cột sau rộng bằng nhau và canh giữa; bảng có tiêu đề nằm ở dòng đầu thì dòng đó đậm, nền hồng. Các dòng cao bằng nhau, vừa đủ cho dòng cao nhất; riêng dòng nhiều chữ (cao hơn 60 pt) thì để cao riêng. Bảng có hình, bảng chứa phương án A. B. C. D. và bảng nằm ngoài câu hỏi thì giữ nguyên.
- Bấm **Format** lần nữa được: câu đã đúng form được để yên (kể cả màu, cách dòng bạn chỉnh tay), chỉ câu mới gõ thêm được xếp vào form. Muốn xếp lại một câu cũ thì gõ thẻ, ví dụ `[TN]`, vào đầu câu đó.
- Phương án được tô đỏ, tô nền hoặc gạch chân (đáp án đúng) thì chữ A, B, C, D được gạch chân.
- Câu nằm trong bảng được giữ nguyên, chưa format.
- Font, cỡ chữ, màu cũ của file được bỏ hết để theo form. Bản cũ nằm trong `Sao lưu MathType`.

Làm nhiều file: mở **TDE Tools** ở Desktop, bật công tắc **Xếp theo format**, chọn loại rồi bấm **Sửa**. Đổi loại thì các file vừa xong chuyển lại thành chờ sửa.

Lưu PDF: dùng Save as PDF của Word hay in bằng **Microsoft Print to PDF** đều được. File làm bằng bản cũ, hoặc có công thức vừa sửa trong MathType, thì bấm **Chuẩn Euclid 12** (hay Format) một lần trước khi Save as PDF, nếu không Word sẽ làm mất ngoặc trong PDF.

## Đánh dấu nguồn đề

Bấm **Đánh dấu nguồn** ở cuối thẻ Home. Tên nguồn được điền sẵn theo tên file (`GK2 - 2025 2026 - THPT Duy Tân.docx` ra `GK2 25-26 THPT Duy Tân`), sửa lại nếu cần rồi bấm **Ghi nguồn**. Đầu mỗi câu có **(GK2 25-26 THPT Duy Tân)** chữ đậm, xanh lá. Phần còn lại của file giữ nguyên.

- Câu đã có nguồn thì giữ nguyên.
- **Đổi hoặc xoá nguồn:** ô **Áp dụng cho** liệt kê các nguồn đang có trong file kèm số câu. Chọn một nguồn, gõ tên mới rồi bấm **Đổi nguồn**, hoặc bấm **Xoá nguồn**. Chỉ những câu mang đúng nguồn đó bị sửa; muốn sửa hết thì chọn dòng cuối **Tất cả nguồn đang có**.
- File gom nhiều đề: gõ dòng `[NGUỒN] GK2 25-26 THPT Duy Tân` trước mỗi đề, rồi bấm **Format** hoặc **Đánh dấu nguồn**. Các câu bên dưới lấy nguồn đó tới dòng `[NGUỒN]` kế tiếp; dòng này tự biến mất.
- Nhiều file một lúc: mở **TDE Tools** ở Desktop, thêm file, bật công tắc **Ghi nguồn đề**, **tích vào các đề cùng nguồn** rồi gõ nguồn. Ô tích chỉ để chọn file ghi nguồn: nút **Sửa** vẫn sửa mọi file đang chờ. Tắt công tắc thì nguồn đã có trong file được giữ nguyên. Chỉ những file đang tích nhận nguồn đó. Đề nguồn khác: bỏ tích, tích các đề kia rồi gõ tiếp. Có nút **Chọn tất cả**. Nguồn sẽ ghi hiện ngay dưới tên từng file; để trống thì không ghi. Xong bấm **Sửa**. Gõ nhầm thì tích lại file, sửa ô nguồn rồi bấm **Sửa** lần nữa.

## Đổi màu, cỡ chữ công thức

Bôi đen cả chữ lẫn công thức, đổi màu hoặc cỡ chữ của Word như bình thường, rồi bấm **Theo màu, cỡ chữ** (cạnh nút Chuẩn Euclid 12). Nút này áp dụng cho cả file: mọi công thức lấy màu và cỡ chữ đang đặt ở chỗ của nó. Muốn về như cũ thì đặt lại chữ đen, cỡ 12 rồi bấm lần nữa. Công thức có nhiều màu sẵn (`\textcolor{red}{x}+y`) giữ nguyên màu.

## Công thức quá dài

Công thức dài hơn dòng (hoặc hơn ô bảng) được liệt kê kèm vài chữ đứng gần để tìm. Chương trình không tự ngắt: hãy tách làm hai công thức hoặc xuống dòng.

## Tiếng Việt trong công thức

Gõ Unikey Unicode bình thường ngay trong `$...$`, rồi bấm **Chuẩn Euclid 12**: `$x=1 hoặc x=2$`, `$V_{chóp}$`, `\begin{cases} x^2 & nếu x\ge 0 \\ ... \end{cases}`.

- Từ có dấu và các từ không dấu đứng cạnh nó ("không gian mẫu") tự thành chữ. Cụm không có dấu nào ("khi", "hay") thì gõ `\text{ khi }`.
- Chữ hiện bằng Palatino Linotype có sẵn trong Windows, nên máy không cài TDE Tools vẫn xem và in đúng.
- Chữ gõ thẳng trong cửa sổ MathType thì dùng nét mảnh như Euclid, nghiêng hay đứng theo kiểu đang gõ. Trong Word các chữ này là đường nét nên máy khác cũng xem và in đúng.
- Gõ chữ Việt thẳng vào cửa sổ MathType (**Insert Inline**): Unikey để Unicode, bấm `Ctrl+Shift+E` (kiểu Text) trước khi gõ chữ để cả từ đứng thẳng, gõ xong về Word bấm **Chuẩn Euclid 12**. Phần này chạy ngầm khi Word mở và tự tắt khi Word đóng. Nó mượn clipboard trong lúc gõ rồi trả lại khi rời MathType; công thức hay đối tượng nhúng đang chép dở có thể chỉ còn dạng chữ/ảnh.
- Máy không cài tiếng Việt: công thức có chữ Việt được giữ nguyên và báo ra.

## Dấu $ chỉ tiền

`100$ hoặc 200$`, `$5 và $7` được hiểu là tiền và giữ nguyên. Công thức đứng cạnh vẫn nhận: `Vé 20$; tính $x^2$`.

## Sửa nhiều file một lúc

1. Mở **TDE Tools** ở Desktop (cửa sổ mang tên **Tâm Đức Education**), kéo file `.docx` hoặc cả thư mục vào (hoặc bấm **Thêm file...**).
2. Bấm **Sửa**. Mọi công thức ra MathType, font Euclid 12, sửa thẳng vào file đó.

- Bản gốc được chép vào thư mục `Sao lưu MathType` nằm cạnh file, tên kèm ngày giờ, trước khi sửa. Không sao lưu được thì không sửa.
- Mỗi file giữ bản sao lưu đầu tiên và 10 bản mới nhất. Bản cũ hơn nữa, đã quá 30 ngày, được chuyển vào Thùng rác.
- File đang mở thì báo lỗi, không đụng tới. Đóng file rồi bấm **Sửa** lại, chương trình chỉ làm file chưa xong.
- Trong lúc sửa: dòng trạng thái hiện `Đang sửa file 3/10`; chuột phải hoặc menu ba chấm có **Tạm dừng sau file này** / **Tiếp tục** / **Dừng hẳn** (nút chính đổi thành **Dừng** khi đang chạy, **Tiếp tục** khi đã tạm dừng). Tạm dừng chỉ có hiệu lực sau khi file đang sửa xong; các file sau vẫn ở trạng thái **Chờ sửa** và có thể kéo thêm file khi đang tạm dừng. Đang chạy/tạm dừng thì không đổi được Format, không xem trước hay hoàn tác.
- Khi xong mẻ (không còn file chờ): hiện bảng tổng kết **chỉ các file làm trong lần bấm Sửa này** (không gồm file đã xong từ mẻ trước): số file sửa xong, không có gì phải sửa, cần xem lại, bị lỗi, tổng công thức đã sửa và thời gian chạy (không tính lúc tạm dừng thực sự). Có file lỗi/cần xem thì bấm **Xem file cần xem lại** để mở file đó hoặc **Xuất file chẩn đoán** ngay tại hộp tổng kết; bấm **Dừng hẳn** giữa chừng thì chưa có tổng kết, các file còn lại vẫn **Chờ sửa**.
- Màu xanh: xong. Màu cam: có công thức giữ nguyên hoặc bị tràn lề, bấm vào để xem. Màu đỏ: chưa sửa được.
- Muốn xem file: bấm **Mở trong Word** ở dòng của file đó, hoặc bấm đúp vào file. Bấm một lần vào file thì xem chi tiết: sửa được gì, chỗ nào cần xem lại. Trước khi bấm **Sửa** thì đóng file lại.
- Muốn xem trước trước khi sửa: mở ô chi tiết của file đang chờ sửa thì tự hiện bản **Xem trước nhanh** (không gọi MathType). Chuột phải vào file hoặc menu ba chấm có **Xem trước nhanh** và **Xem trước đầy đủ (format)** (cần bật **Xếp theo format**; có gọi MathType, xếp thử thật để biết cảnh báo bố cục). Xem trước không ghi file hay tạo sao lưu; đang sửa thì không xem trước được, đang xem trước đầy đủ thì chưa bấm **Sửa** được, có thể chọn **Dừng xem trước**.
- Muốn lấy lại bản cũ: bấm chuột phải vào file, chọn **Hoàn tác bản gần nhất** (bản đang có cũng được sao lưu lại trước khi thay). Chọn **Mở thư mục sao lưu** để xem các bản khác; menu ba chấm có **Mở bản sao lưu**, **Xoá danh sách**, **Xuất file chẩn đoán** và **Báo lỗi qua Facebook**. Khi tạo file chẩn đoán, đường dẫn file được chép vào clipboard (thay nội dung clipboard hiện tại).

Tự nhận trong cùng một file: TeX (`$..$`, `$$..$$`, `\(..\)`, `\[..\]`; riêng `$$` và `\[` được nằm trên nhiều đoạn liền nhau như khi chép từ web), Equation của Word (Mathpix, web), Equation Editor 3.0, MathType khác font.

- Cần MathType 7 cài trên máy. Cài chỗ khác thì đặt biến `MATHTYPE_DIR`.
- Ký hiệu TeX nhận được: hàm `\tg`, `\cotg`, `\sup`, `\gcd`, `\pmod`...; phủ định `\nmid`, `\nparallel`, `\not\vdots`, `\not` trước hầu hết ký hiệu; ngoặc `\lfloor`, `\lceil`, `\langle`, `\|a\|`; mũi tên có chữ `\xrightarrow`, `\xleftarrow`, `\xrightleftharpoons`; `\mathbb`, `\mathfrak`, `\begin{split}`, `\begin{equation}` nằm trong `$..$`. `\|` đứng giữa hai tên đường thẳng (`AB \| CD`) là dấu song song, bao quanh một biểu thức là độ dài. Chưa nhận: `\iint`, `\oint` (làm MathType sập), `\hookrightarrow`, `\ce{..}`.
- Công thức không đọc được sẽ giữ nguyên và được liệt kê trong ô chi tiết. Gõ thiếu dấu `$` đóng cũng được báo. Công thức làm MathType sập thì bị bỏ qua và báo tên, các công thức khác vẫn được sửa.
- Công thức đã vẽ được nhớ ở `%LOCALAPPDATA%\MTNhanh`; xoá thư mục đó thì lần sau vẽ lại từ đầu. File `nhatky.txt` trong đó ghi giờ, tên file và lỗi, chỉ nằm trên máy bạn — **không gửi thô file này** vì có tên file/đường dẫn máy; hãy dùng **Xuất file chẩn đoán**. File `thong-ke.txt` ghi các mẻ gần nhất (số file, công thức đã sửa, thời gian) và mục thống kê trong file chẩn đoán. File `chan-doan-*.txt` (menu **Xuất file chẩn đoán** / **Báo lỗi qua Facebook** hoặc lệnh `--chan-doan`) gom phiên bản máy, Word, MathType, thống kê mẻ và nhật ký đã lọc; không ghi nội dung đề hay công thức, đường dẫn tài khoản được thay bằng tên chung.
- Không chạy song song nhiều lệnh MathType: MathType dùng chung vùng nhớ, ảnh sẽ bị lẫn. Chương trình tự xếp hàng.
- Lệnh `mt-nhanh`: bộ cài đặt vào `%LOCALAPPDATA%\Programs\MT Nhanh\lenh` và thêm thư mục đó vào PATH của người dùng. Đó là bản sao của `MT-Nhanh.exe` kiểu console, nên Terminal hay AI gọi thì chờ tới lúc xong và nhận được mã thoát: 0 xong, 1 xong nhưng có chỗ cần xem, 2 không làm được. Terminal, phần mềm đang mở phải mở lại mới thấy lệnh.
- Dòng lệnh: `--sua file.docx` sửa thẳng có sao lưu, `--sua --theo file.docx` công thức theo màu, cỡ chữ Word, `--moi file.docx` ghi ra `_MathType.docx`, `file.docx --ra ketqua.docx` ghi ra file khác (luôn có file, kể cả khi không phải sửa gì; không dùng chung với `--sua`), `--kiem file.docx` chỉ kiểm, `--sua --format sach file.docx` xếp theo format (`sach`, `tam-duc` hoặc `de-on`; không ghi loại là `sach`), `--xem-truoc file.docx` xem trước nhanh không ghi file (nhận `--theo`, `--nguon`, `--doi-nguon`, `--json`; mã thoát 0 sạch, 1 có cảnh báo, 2 lỗi mở file), `--xem-truoc --format sach file.docx` xem trước đầy đủ theo format (có gọi MathType; nhận `--nguon`, `--doi-nguon`, không dùng `--theo`/`--chi-nguon`; không dùng chung với `--sua`, `--moi`, `--kiem`, `--pdf`, `--ra`), `--hoan-tac file.docx` khôi phục bản sao lưu gần nhất (thêm `--ban "đường dẫn"` để chọn bản khác), `--chan-doan [file.txt]` xuất thông tin chẩn đoán (không ghi file thì in ra màn hình; có file thì ghi đè), `--doctor` kiểm tra gõ tiếng Việt trong MathType (file nút Word, font, móc bàn phím, tiến trình ẩn `--go-viet`, lớp cửa sổ MathType; lưu `%LOCALAPPDATA%\MTNhanh\doctor.txt`). Thêm `--pdf` thì xuất luôn PDF cạnh file Word, thêm `--json` thì in kết quả cho chương trình khác đọc. Ví dụ `mt-nhanh --sua de.docx --pdf --json`.
- JSON xem trước: `se_doi` chỉ đếm công thức; bảng TeX, đổi số tiêu đề phần và tràn lề xem ở `dem.bang`, `dem.so`, `dem.tran`; nguồn ở `nguon`.
- Mỗi lần gọi, MathType tốn thời gian gần như cố định dù công thức ngắn hay dài. Chương trình xếp 40 công thức vào một lần gọi rồi cắt ra; không khớp thì tự chia nhỏ hoặc vẽ lẻ.
- Kiểm khi sửa mã: `cargo test --release` (không cần MathType), và `mt-nhanh --soat file.docx` so từng công thức vẽ gộp với vẽ lẻ, phải ra `khác 0`.
- Gõ tiếng Việt thẳng trong cửa sổ MathType: `src/goviet.rs` (`--go-viet`, Word gọi qua `onLoad` của thanh nút, `MTNhanh_Nap` trong `khuon/nut.vba`). Cửa sổ MathType không nhận Unicode, nên móc phím chặn chữ Việt Unikey gửi tới rồi dán MTEF thay vào. Khi đang gõ trong MathType, chương trình tạm giữ clipboard của bạn (tối đa 64 MB; mỗi ảnh tối đa 32 MB — ảnh lớn hơn có thể không được trả lại).
- Tiếng Việt: `src/viet.rs`. MathType chỉ vẽ được bảng mã Tây Âu, nên mỗi chữ Việt nằm ở một ô của font riêng MTNhanhViet / MTNhanhHoa (dựng từ STIX, giấy phép SIL OFL, độ rộng theo Palatino); ảnh trong Word được đổi sang Palatino Linotype. `khuon/tao-font-viet.py` sinh font và `src/bangviet.rs`. Sửa độ rộng thì phải đổi tên font, vì MathType đang mở còn nhớ độ rộng cũ. Cài im lặng không kèm tiếng Việt: `--cai --im --khong-viet`.
- Chữ gõ thẳng trong MathType: font MTNhanhMong / MTNhanhMongHoa (đứng và nghiêng), dựng bằng `khuon/tao-font-mong.py` từ cmr10, cmti10 (giấy phép BaKoMa). Xem ảnh thử: `cargo test anh_mong -- --ignored`.
- Cập nhật: `src/capnhat.rs` hỏi các bản phát hành trên GitHub (tag `v<bản>`, đính kèm đúng một file `.exe`; bản nháp, bản thử không tính), không gửi thông tin nào của người dùng, và chỉ chạy file khi mã SHA-256 khớp với mã GitHub công bố **và** có chữ ký của tác giả (`src/chuky.rs`); thiếu khoá công khai hoặc thiếu/sai chữ ký thì từ chối cài. Cách ký ở README.
- Ngoặc và màu sửa ngay trên mã MTEF: `src/ngoac.rs`. Màu, cỡ chữ, độ rộng dòng của Word: `src/kieu.rs`. Hoàn tác và bảo vệ bản sao lưu vừa dùng: `src/taicho.rs`. File chẩn đoán (phiên bản registry/FileVersion, lọc nhật ký): `src/chandoan.rs`. Xem trước (`src/xemtruoc.rs`) dùng chung `chuan_bi_form` với `lam_form`; GUI chạy tiến trình con `--xem-truoc --json` nên không giữ MathType và bấm Dừng là kill con. Hàng đợi (`src/cuaso.rs`): tiến độ `Tin::TienDo { xong, tong }` cộng dồn theo file trong `src/main.rs` (`--dot` nhiều đợt không reset về 0), tạm dừng giữa file bằng `Condvar`, tổng kết mẻ tính từ `DS` lúc xong. Khuôn `\iint`, `\oint`, `\bigcup` và `\coprod` không cận, khuôn một bên của ⌊ ⌈ làm MT6.dll sập, đừng thêm.
- Ký hiệu ít gặp: bảng trong `src/kyhieu.rs` (lệnh, Unicode, font, ô). Ô và mã lấy từ bảng mã trong MathType.exe, khớp với file `.afm` của bộ Euclid. Ngoặc co giãn dùng mã riêng của MathType, không phải Unicode; sai mã thì nó vẽ `(` mà không báo, nên thêm ngoặc hay khuôn mới phải vẽ thử rồi xem hình.
- MathType được gọi trong tiến trình con (`--dot`, `src/dot.rs`). Tiến trình con ghi vào file tạm đang vẽ công thức nào, nên khi nó sập thì tiến trình mẹ biết công thức nào gây ra, bỏ riêng công thức đó rồi vẽ tiếp.
- Ghi chú phát hành: viết `ghi-chu/v<bản>.md`, mở đầu bằng `### Tóm tắt` và 1 đến 3 gạch đầu dòng ngắn (dưới 160 chữ), rồi dùng nguyên file làm nội dung trên Releases: `gh release create v<bản> TDE-Tools-Setup-v<bản>.exe --title "TDE Tools v<bản>" --notes-file ghi-chu/v<bản>.md` (bắt buộc đính kèm thêm file `.exe.ky`). Cửa sổ cập nhật lấy đúng phần Tóm tắt này; thiếu file thì `cargo test` báo hỏng. Số bản cách để bắt cập nhật: `BAT_BUOC` trong `src/capnhat.rs`, có tác dụng với máy đang dùng từ 2026.12.15.
- Cửa sổ chính: `src/cuaso.rs` lo trạng thái và việc bấm, `src/ve.rs` lo màu, font, thẻ bo tròn và phép xếp chỗ. Font và logo dựng bằng `khuon/tao-giao-dien.py`. Bản debug: đặt `TDE_DPI=144` để xem cửa sổ ở 150%.
- Biên dịch lại: `cargo build --release`. Bộ cài chính là file exe đó đổi tên thành `TDE-Tools-Setup-v<bản>.exe`. Đổi số bản ở `Cargo.toml` và `khuon/app.rc` (dịch lại bằng `rc /fo app.res app.rc`).
