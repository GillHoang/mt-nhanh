# Giao diện TDE Tools kiểu One UI

Ngày 26/12/2026. Trạng thái: **đã duyệt và làm xong**, có trong bản 2026.12.18.

## Mục đích

Cửa sổ TDE Tools dễ dùng hơn: nhìn vào là biết bấm đâu, file nào xong, file nào phải xem lại. Kiểu trình bày theo One UI của Samsung: tiêu đề to, thẻ bo tròn, công tắc gạt, một nút chính lớn ở dưới cùng.

Đã thống nhất: hướng trình bày theo bản mẫu đã xem, và thay giao diện ngay trong TDE Tools, không làm app mới. Các chi tiết còn lại trong bản này là đề xuất.

## Cửa sổ mới

```
┌──────────────────────────────────────────────────┐
│  TDE Tools                     [+ Thêm file] [⋮] │
│  3 file đang chờ sửa                             │
│ ╭──────────────────────────────────────────────╮ │
│ │ Đề giữa kì 2 Toán 11.docx    [Mở trong Word] │ │
│ │ Chờ sửa                                      │ │
│ │ ──────────────────────────────────────────── │ │
│ │ Đề ôn chương 5.docx          [Mở trong Word] │ │
│ │ Chờ sửa                                      │ │
│ ╰──────────────────────────────────────────────╯ │
│ ╭──────────────────────────────────────────────╮ │
│ │ Xếp theo form Tâm Đức                  (●  ) │ │
│ │ Ghi nguồn đề                           (●  ) │ │
│ ╰──────────────────────────────────────────────╯ │
│  Bản cũ luôn được cất lại       (  Sửa 3 file  ) │
└──────────────────────────────────────────────────┘
```

### Khác bản mẫu một chỗ: ô tích

Hiện nay ô tích cạnh tên file **chỉ** dùng để chọn file ghi nguồn, còn nút Sửa luôn sửa mọi file đang chờ. Ô tích tròn to cạnh nút "Sửa 3 file" sẽ khiến người dùng tưởng bỏ tích là không sửa file đó.

Vì vậy thêm công tắc **Ghi nguồn đề**, mặc định tắt:

- Tắt: không có ô tích, không có ô gõ nguồn. Khi sửa thì không đụng tới nguồn đã có trong file.
- Bật: hiện ô tích ở từng file, ô gõ nguồn và nút **Chọn tất cả**, dùng như hiện nay. Nguồn đã gõ hiện dưới tên file.
- Tắt rồi bật lại thì tên nguồn đã gõ vẫn còn.

### Các trạng thái

| Lúc | Người dùng thấy |
|---|---|
| Chưa có file | Một thẻ lớn "Kéo file Word hoặc thư mục vào đây" và nút **Thêm file**. Nút Sửa mờ |
| Đang chờ | Nút **Sửa N file**. N là số file đang chờ cộng số file bị lỗi |
| Đang sửa | Dòng của file hiện việc đang làm. Nút đổi thành **Dừng**. Bấm Dừng thì báo "Sẽ dừng sau file đang sửa" |
| Xong | Chữ xanh lá, có dấu ✓ |
| Cần xem lại | Chữ cam, có dấu ! |
| Bị lỗi | Chữ đỏ, có dấu ✕. Nút **Sửa N file** dùng để làm lại |
| Có bản mới | Thẻ mỏng trên cùng: "Đã có bản ..." và nút **Cập nhật** |

- **Chi tiết:** bấm vào một file thì mở thẻ chi tiết dưới danh sách, bấm lần nữa thì đóng. Sửa xong mà có file lỗi hoặc cần xem lại thì tự mở chi tiết của file đó.
- **Nút ba chấm:** Mở bản sao lưu, Xoá danh sách, Báo lỗi qua Facebook, dòng phiên bản và tác giả.
- **Kéo thả:** thả vào đâu trong cửa sổ cũng nhận.
- **Bấm từ Word:** vẫn là cửa sổ này, tự chạy rồi tự đóng như hiện nay.

## Giữ nguyên

- Toàn bộ phần xử lý công thức, form, nguồn, sao lưu, cập nhật, và các nút trong Word.
- Cách tính file nào được sửa, câu chữ kết quả, bước hỏi khi đóng lúc đang sửa.
- Format mặc định tắt mỗi lần mở, như hiện nay.
- Dùng được bằng bàn phím: Tab, mũi tên, phím cách, Enter.

## Chưa làm đợt này

- Nền tối.
- Các hộp thông báo, hộp cài đặt và hộp "Đánh dấu nguồn" mở từ Word: vẫn theo kiểu Windows.
- Tính năng AI, thêm chức năng mới.

## Như thế nào là hỏng

- Người đang dùng không tìm thấy một chức năng cũ.
- Mở app chậm hơn, hoặc phải cài thêm thứ khác mới chạy.
- Chữ tiếng Việt nhoè, mất dấu, hoặc nút bị khuất trên máy màn hình nhỏ.

## Các cách làm đã xét

| Cách | Được | Mất |
|---|---|---|
| **A. Tự vẽ trên cửa sổ hiện có (chọn)** | Không thêm thư viện, file cài gần như không đổi, mở nhanh như cũ | Phải tự vẽ thẻ, công tắc, nút bo tròn |
| B. Trang web nhúng trong app (WebView2) | Giống bản mẫu nhất, dễ trang trí | Cần WebView2 trên máy, mở chậm hơn, tốn bộ nhớ hơn |
| C. Thư viện giao diện của Rust (Slint, egui) | Có sẵn nút, công tắc | File cài nặng hơn, gõ tiếng Việt và trình đọc màn hình phải kiểm lại từ đầu |

Chọn A vì khớp nhất với yêu cầu nhẹ và không phải cài thêm.

## Ghi chú kỹ thuật

- Chỉ đổi phần cửa sổ chính trong `src/cuaso.rs`. Phần vẽ (thẻ, nút, công tắc, màu, cỡ chữ) tách ra file mới `src/ve.rs`.
- Hình bo tròn vẽ bằng GDI+, có sẵn trong Windows; chỉ bật thêm mục `Win32_Graphics_GdiPlus` của `windows-sys`. Chữ vẫn vẽ bằng GDI. Font Montserrat rút gọn, nhúng sẵn trong app (`khuon/ui.ttf`, `khuon/ui-dam.ttf`), dựng bằng `khuon/tao-giao-dien.py`.
- Logo Tâm Đức: hình lục giác cạnh tên app; logo đầy đủ hiện trong thẻ trống khi chưa có file.
- Giữ control thật của Windows (nút, ô tích, ô gõ, danh sách) và chỉ vẽ lại vẻ ngoài, để bàn phím, bộ gõ tiếng Việt và trình đọc màn hình vẫn chạy.
- Danh sách vẫn là ListView, mỗi dòng cao hơn. **Chỗ khó nhất:** nút "Mở trong Word" và ô tích trong từng dòng. Làm thử phần này trước.
- `nguon_lenh`: công tắc nguồn tắt thì không truyền tham số nguồn nào, kể cả khi file đã được app ghi nguồn trước đó. Lệnh "Đánh dấu nguồn" từ Word không phụ thuộc công tắc.
- Cỡ mở đầu 720 × 640, nhỏ nhất 640 × 480, không bao giờ lớn hơn vùng làm việc của màn hình. Thiếu chỗ thì danh sách co lại và cuộn; nút Sửa luôn thấy.
- Màu: nền `#F2F3F7`, thẻ `#FFFFFF`, chữ `#1C1C1E`, chữ phụ `#4A4E55`, xanh chính `#0B66E4`, xong `#1B7A2E`, xem lại `#9A5200`, lỗi `#C42B1C`. Windows đang bật tương phản cao thì dùng màu hệ thống.

## Kiểm trước khi giao

- Toàn bộ test hiện có, cộng test mới cho nhãn nút, trạng thái, bố cục và công tắc nguồn.
- Chụp cửa sổ ở 100%, 125%, 150% và cỡ màn hình 1366 × 768: chưa có file, 1 file, 30 file, tên file dài.
- Chạy thật: sửa nhiều file, bấm Dừng, file lỗi, kéo thư mục, ghi nguồn, bấm nút từ Word, có bản cập nhật.
- So dung lượng file cài với bản 2026.12.17 (7,67 MB).
