# Sổ tay xử lý sự cố TDE Tools

Dùng khi người dùng báo lỗi chung chung; mục tiêu là lấy đúng dữ kiện và có biện pháp tạm ngay tại máy.

## Thông tin cần lấy trước tiên

1. Bấm **Xuất file chẩn đoán** trong hộp tổng kết/báo lỗi hoặc menu ba chấm. File `chan-doan-*.txt` đã lọc đường dẫn/tên file; **không gửi thô `%LOCALAPPDATA%\MTNhanh\nhatky.txt`** vì file đó có tên file và đường dẫn máy.
2. Ghi lại: phiên bản TDE Tools, Word, MathType (file chẩn đoán tự gom), thao tác ngay trước khi lỗi (Sửa / Xem trước đầy đủ / Format / PDF / Cập nhật), file có bị khóa hay độc quyền không.
3. Gửi kèm file `.docx` gây lỗi nếu lỗi lặp lại với một file cụ thể (không phải lỗi MathType cài đặt).

## Triệu chứng → kiểm tra → xử lý tạm

| Triệu chứng | Kiểm tra | Xử lý tạm |
|---|---|---|
| MathType đang bận / không kết nối được | File chẩn đoán: MathType có đúng thư mục? Có nhiều TDE Tools/Word đang chạy? | Lưu, đóng hết Word và MathType, mở lại TDE Tools rồi thử một file. |
| MathType sập khi vẽ một công thức | Nhật ký có dòng `MathType sập khi vẽ ...` và số công thức? | Công thức nghi vấn được bỏ riêng, các công thức khác vẫn xong; sửa công thức đó bằng MathType tay. |
| Hàng đợi đứng / tạm dừng không tiếp tục | Còn file `Chờ sửa`? Nút chính đang ghi **Tiếp tục** hay **Dừng**? | Bấm **Dừng hẳn**, đóng TDE Tools, mở lại; kiểm tra ổ đĩa còn chỗ không. |
| File Word lỗi mở / đang mở trong Word | Tên chương trình giữ file hiện trong thông báo | Đóng Word (kể cả Word chạy ngầm nếu còn), bấm Sửa lại. |
| Công thức dài bị tràn lề | Cảnh báo trong tổng kết/xem trước | Tách công thức làm hai hoặc giảm cỡ chữ; bản gốc vẫn trong `Sao lưu MathType`. |
| Bộ nhớ đệm hỏng / MathType vẽ sai sau khi sửa cache | Dung lượng `congthuc-5.kho` bất thường hoặc lỗi lặp lại mọi file | Đóng TDE Tools, xoá `%LOCALAPPDATA%\MTNhanh\congthuc-5.kho` (và file `congthuc-*.kho` cũ) rồi mở lại; lần đầu sẽ chậm hơn do vẽ lại. |
| Cập nhật báo sai chữ ký / không tải được | File chẩn đoán có `tải ... lỗi ...`; mạng có bị chặn GitHub không? | Tải `TDE-Tools-Setup-v<bản>.exe` và `.exe.ky` tại mục Releases, đặt cạnh nhau, chạy exe; không nhận bản thiếu chữ ký. |
| Mất nhóm nút Tâm Đức trên thẻ Home của Word | `%APPDATA%\Microsoft\Word\STARTUP\MT Nhanh.dotm` còn không; Word có đang mở lúc cập nhật? | Đóng hết Word rồi mở TDE Tools một lần để tự tạo lại nút (`nut::sua_neu_can`), sau đó mở lại Word. Nếu vẫn thiếu, chạy lại bộ cài bản mới khi Word đã đóng. |
| Không gõ được tiếng Việt trong MathType (dù có nhóm nút) | Mở Word + MathType rồi chạy `mt-nhanh --doctor`, xem các dòng LỖI/CẢNH BÁO và gửi `%LOCALAPPDATA%\MTNhanh\doctor.txt`. | Làm theo dòng cuối `KẾT LUẬN`: tạo lại nút, bật font, tắt phần mềm chặn móc bàn phím hoặc khởi động lại `MT-Nhanh.exe --go-viet`. |
| Bản mới cài xong nhưng thiếu nút trong Word | Word còn chạy ngầm/tiến trình cũ? | Khởi động lại máy hoặc đóng winword.exe rồi mở lại Word; gỡ rồi cài lại nếu vẫn thiếu. |
| Xuất PDF lỗi | Word có cài không? File có đang mở? Bản PDF cũ có tồn tại? | Đóng file, thử lại; bản PDF cũ được đổi tên `... (cũ).pdf` chứ không mất. |

## Kiểm tra thêm / sự cố hàng loạt

- Xem `thong-ke.txt` trong `%LOCALAPPDATA%\MTNhanh`: 10 mẻ gần nhất có số file, số công thức đã sửa, lỗi và thời gian; dùng để so trước/sau khi cập nhật.
- Khi có lỗi hàng loạt: lấy file chẩn đoán của một máy đại diện, kiểm tra phiên bản Word/MathType, thử một file nhỏ không có công thức và một file có công thức.
- Không đăng log/tên file người dùng lên kênh công khai; che thêm nếu cần.
- Khôi phục bản cũ: chuột phải file → **Hoàn tác bản gần nhất** (bản đang có được sao lưu lại trước khi thay).

## Phát hành bản sửa

1. Sửa mã, chạy `cargo test --locked` và `cargo test --locked --release`, clippy đúng lệnh CI.
2. Cập nhật `ghi-chu/v<bản>.md`; đổi số bản ở `Cargo.toml` và `khuon/app.rc`.
3. Build `--release --locked`, ký bằng khoá riêng, đẩy tag/release kèm cả `.exe` và `.exe.ky`, kiểm chữ ký e2e.
