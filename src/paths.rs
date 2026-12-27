//! Duong dan va hang dung chung, chi phu thuoc std de cac module khong phai goi vong qua nhau.
use std::path::PathBuf;

/// Thu muc du lieu cua chuong trinh (%LOCALAPPDATA%\MTNhanh)
pub fn du_lieu() -> Option<PathBuf> { Some(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("MTNhanh")) }

pub const BAN: &str = env!("CARGO_PKG_VERSION");
pub const TEN: &str = "Tâm Đức Education";
pub const TAC_GIA: &str = "GillHoang (Hoàng Hải Anh)";
pub const BAO_LOI: &str = "https://www.facebook.com/gdtamduc.gillhoang";
pub const KET_QUA: &str = "ketqua.txt";
pub const TEP_NGUON: &str = "nguon.txt";
