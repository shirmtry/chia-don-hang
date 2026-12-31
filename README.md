# 🍜 Chia Tiền Hóa Đơn
**Ăn chung một bàn, ai cũng ngại tính tiền? Nhập tổng bill, số người là ra ngay phần mỗi người.**

_Tính tiền chia đều cho nhóm, có tip và phụ phí, chạy 100% trên trình duyệt._

![Rust](https://img.shields.io/badge/Rust-WebAssembly-1d4e3e?style=for-the-badge&logo=rust)
![Privacy](https://img.shields.io/badge/Privacy-100%25%20Client--Side-1d4e3e?style=for-the-badge)
![License](https://img.shields.io/badge/License-MIT-22c55e?style=for-the-badge)

## 💡 Tại sao lại làm tool này?

Đi ăn nhóm mà **chia tiền lẻ bằng nhẩm** hay bị thiếu vài nghìn, người trả bill chịu thiệt. Tool này tính đúng cả tip lẫn phí giao hàng.

Có nút **copy** để gửi vào nhóm chat, khỏi phải giải thích.

## ✨ Tính năng nổi bật

* 🧮 **Chia đều chuẩn từng đồng**: Tổng bill + tip + phụ phí chia cho số người.
* 💸 **Có tip và phí khác**: Nhập % tip và phí ship hoặc phí phục vụ.
* 🪙 **Làm tròn lên**: Tùy chọn làm tròn lên 1.000đ cho dễ chuyển khoản.
* 📋 **Copy kết quả**: Một nút copy nội dung chia tiền để gửi nhóm chat.
* 🔒 **Riêng tư 100%**: Mọi thứ xử lý ngay trên máy bạn. Không có server, không lưu dữ liệu của bạn đi đâu cả.

## 🚀 Chạy nhanh trên máy

Cài Rust stable bằng rustup. Chạy hai lệnh sau một lần để cài đích WebAssembly và Trunk.

```shell
rustup target add wasm32-unknown-unknown
cargo install trunk --locked
```

```shell
git clone https://github.com/shirmtry/chia-don-hang.git
cd chia-don-hang
cargo test --locked
trunk serve
```

Mở http://localhost:5173. Trunk biên dịch Rust thành WebAssembly và tạo mã nạp mô-đun cho trình duyệt.

```shell
trunk build --release
```

Đưa nguyên thư mục `dist/` lên máy chủ tĩnh. Máy chủ cần trả về `application/wasm` cho tệp `.wasm`. Đường dẫn tài nguyên tương đối cho phép đặt ứng dụng trong thư mục con. Có thể dùng các lệnh npm cũ sau khi cài Trunk.

## 🎮 Cách dùng

1. Nhập tổng tiền hóa đơn.
2. Nhập số người cùng ăn.
3. Thêm % tip và phụ phí nếu có, chọn làm tròn nếu muốn.
4. Xem số tiền mỗi người cần trả và bấm Copy để gửi vào nhóm.

## ☕ Donate / Ủng hộ tác giả

Nếu thấy tool giúp bạn tiết kiệm thời gian, mời tác giả ly cà phê nha **hẹ hẹ**!

| Ngân hàng | Số tài khoản |
| --- | --- |
| **MB Bank** | `0374756847` |

Made with ❤️ & Rust · **Chia Tiền Hóa Đơn**
