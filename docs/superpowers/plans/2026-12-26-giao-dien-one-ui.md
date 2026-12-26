# Kế hoạch: giao diện TDE Tools kiểu One UI

**Mục tiêu:** thay vẻ ngoài cửa sổ chính theo [bản thiết kế](../specs/2026-12-26-giao-dien-one-ui-design.md) đã duyệt ngày 26/12/2026.

**Cách làm:** giữ control thật của Windows, vẽ lại bằng GDI+ qua `NM_CUSTOMDRAW`. `src/ve.rs` lo màu, font, hình bo tròn và phép xếp chỗ; `src/cuaso.rs` lo trạng thái và việc bấm. Làm ngay trong phiên này, không commit.

## Ràng buộc chung

- Không thêm thư viện. Chỉ bật mục `Win32_Graphics_GdiPlus`, `Win32_Graphics_Dwm` của `windows-sys`.
- Không đụng phần xử lý công thức, form, nguồn, sao lưu, cập nhật, nút trong Word.
- Format và Ghi nguồn đề đều tắt mỗi lần mở.
- Cỡ mở đầu 720 × 640, nhỏ nhất 640 × 480, không lớn hơn vùng làm việc.

## Dễ hỏng nhất

1. Tắt công tắc nguồn rồi sửa lại file đã được app ghi nguồn: nguồn trong file phải còn nguyên.
2. Màn hình thấp mà mở cả nguồn lẫn chi tiết: nút Sửa vẫn phải thấy, danh sách vẫn còn ít nhất một dòng.
3. Bấm vào ô tích: chỉ đổi một lần, không bị đổi hai lần.
4. Tên file hoặc câu báo rất dài: cắt bằng dấu "…", không đè lên nút.
5. Đang sửa mà vẽ lại liên tục: không nháy, không treo.

## Việc 1: `src/ve.rs`

- [x] `mau(M) -> COLORREF`: bảng màu trong bản thiết kế; đang bật tương phản cao thì dùng màu hệ thống.
- [x] `the`, `vien`, `net`, `tron`, `chu`: thẻ bo tròn, viền, nét, hình tròn, chữ.
- [x] `bo_cuc(rong, cao, &Co) -> BoCuc`: xếp chỗ, thuần tính toán, theo đơn vị 96 dpi.
- [x] Test `bo_cuc_du_cho`: ở 624 × 441 và 704 × 601, với mọi tổ hợp có bản mới, có nguồn, có chi tiết, từ Word: không vùng nào đè nhau, không vùng nào ra ngoài, danh sách cao ít nhất 60.

## Việc 2: danh sách trong `src/cuaso.rs`

- [x] ListView không tiêu đề, dòng cao 64, tự vẽ tên, trạng thái, nút "Mở trong Word", ô tích.
- [x] `vung(x, rong, nguon) -> Vung {Tich, Nut, Dong}`: bấm trúng chỗ nào của dòng. Test `bam_trung_vung`.
- [x] Bấm dòng thì mở, đóng chi tiết. Bấm chuột phải, phím cách và menu cũng làm được các việc đó.

## Việc 3: cả cửa sổ

- [x] Công tắc `FM`, `NC`; nút `THEM`, `BA`, `CN`, `SUA`; menu ba chấm.
- [x] `nguon_lenh(bat, nguon, da)`: tắt thì trả rỗng, lệnh từ Word không phụ thuộc. Test `nguon_tat`.
- [x] `ten_nut_sua(chay, n)`, `tom_tat(dem, chay, dung)`. Test `nhan_va_tom_tat`.

## Việc 4: kiểm

- [x] `cargo test --locked`, clippy như CI, `cargo build --release --locked`.
- [x] Chụp ở 100%, 125%, 150%: chưa có file, 1 file, 30 file, tên dài.
- [x] Chạy thật trên file chép riêng, ghi tiến trình MathType trước và sau.
- [x] Cập nhật `HUONG-DAN.md`. So dung lượng file cài.
