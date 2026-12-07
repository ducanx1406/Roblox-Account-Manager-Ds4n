# Roblox Account Manager • by Ds4n (`v1.0.0`)

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Language: Rust](https://img.shields.io/badge/Written%20in-Rust%20%F0%9F%A6%80-orange.svg)](Cargo.toml)
[![Platform: Windows 10/11 x64](https://img.shields.io/badge/Platform-Windows%2010%2F11%20x64-0078D6.svg)]()
[![Vietnam IP Ready](https://img.shields.io/badge/Vietnam%20IP-100%25%20No%20Web%20Login-10B981.svg)]()

> **Tác giả / Credit:** **Ds4n** (*Cao Duc An*)  
> Ứng dụng quản lý đa tài khoản & mở không giới hạn cửa sổ **Roblox** trên Windows được viết lại **100% bằng ngôn ngữ Rust** siêu nhẹ (~5 MB, chỉ 1 file `.exe` duy nhất, không dùng WebView/Chromium), thiết kế đặc biệt cho người dùng tại **Việt Nam** khi `roblox.com` bị chặn trên trình duyệt web.

---

## ✨ Điểm Nổi Bật (Vì sao có bản Ds4n Edition?)

Tại Việt Nam, trang web `www.roblox.com` và `assetgame.roblox.com` bị chặn/timeout khiến bản *Roblox Account Manager (RAM)* truyền thống (vốn dùng trình duyệt ngầm Chromium/CefSharp để đăng nhập web) hoàn toàn tê liệt. Trong khi đó, ứng dụng máy tính **`RobloxPlayerBeta.exe`** vẫn hoạt động mượt mà.

**Roblox Account Manager • by Ds4n** kết hợp tinh hoa của 2 công cụ nổi tiếng trong một nhân **Rust** duy nhất:
1. **Giao diện quản lý tài khoản & Custom Theme của Roblox Account Manager:** Bố cục 2 cột trực quan (Bảng tài khoản chia Nhóm, Alias, Ghi chú, Ẩn Username, Vào thẳng `Place ID` / `Job ID` / `VIP Link`, Danh sách Server công khai, và **Custom Theme Editor đổi màu trực tiếp**).
2. **Cơ chế Multi-Instance trực tiếp của MultiRoblox:** Chiếm giữ 2 khóa nhân Windows (`ROBLOX_singletonMutex` & `ROBLOX_singletonEvent`) cho phép mở **không giới hạn cửa sổ Roblox cùng lúc** mà không làm văng các tài khoản đang treo.
3. **Cơ chế Đăng nhập Lai (Hybrid Auto-Fill + Session Capture — 0% Web):**
   - **Lần đầu thêm/mở acc:** Thêm `User:Pass` (từng acc hoặc hàng loạt), hoặc mở cửa sổ Roblox trắng. App bật `RobloxPlayerBeta.exe -app`, tự động điền `User:Pass` vào màn hình đăng nhập Roblox và **tự động bắt + lưu phiên `RobloxCookies.dat` riêng cho tài khoản đó**.
   - **Từ lần thứ 2 & khi bấm `🚀 MỞ TẤT CẢ ACC`:** App nạp thẳng phiên đã mã hóa của từng acc vào từng cửa sổ Roblox mới — **vào thẳng tài khoản đã đăng nhập sẵn 100%**, không cần gõ lại mật khẩu, không lo kẹt Captcha hay lệch chuột!

---

## 🖥 Tính Năng Chính

| Nhóm chức năng | Chi tiết |
|---|---|
| **Thêm Acc Không Qua Web (4 chế độ)** | `1. Nhập User:Pass` • `2. Nhập hàng loạt User:Pass` • `3. Mở cửa sổ Roblox trắng tự bắt acc` (hỗ trợ cả 2FA / Quick Login) • `4. Hút ngay Acc đang đăng nhập sẵn trên máy / Nhập Cookie` |
| **Mở 1 Acc / Mở Tất Cả Acc** | Nút **`▶ Mở Acc Đã Chọn`** và **`🚀 MỞ TẤT CẢ ACC`** mở tuần tự toàn bộ danh sách sang từng cửa sổ Roblox độc lập, có thanh tiến trình & nút Dừng bất kỳ lúc nào |
| **Vào thẳng Game / Server** | Nhập `Place ID`, link game, `Job ID` hoặc `VIP:linkcode` để vào thẳng server bằng giao thức `roblox://experiences/start` (không qua web!), kèm cửa sổ **Server List** xem Ping/FPS trực tiếp |
| **Custom Theme Đổi Màu** | 6 bộ giao diện mẫu (*Ds4n Cyber Dark*, *RAM Classic Dark Orange*, *MultiRoblox Midnight*, *Catppuccin Mocha*, *Emerald Matrix*, *Clean Light*) + tự chỉnh 12 vùng màu RGB / mã `#HEX` & độ bo góc |
| **Bảo mật Windows DPAPI** | Mật khẩu và phiên đăng nhập lưu trong `accounts.dat` được mã hóa phần cứng bằng **Windows DPAPI (`CryptProtectData`)** — chỉ tài khoản Windows trên máy bạn mới giải mã được, kèm cơ chế tự khôi phục `.bak` và `.ds4nhold` chống mất phiên gốc |

---

## 🚀 Cài Đặt & Sử Dụng Nhanh

### Cách 1: Tải bản Release `.exe` chạy ngay (Khuyên dùng)
1. Vào mục [**Releases**](https://github.com/ducanx1406/Roblox-Account-Manager-Ds4n/releases) tải file **`Roblox-Account-Manager-Ds4n.exe`** (hoặc gói `.zip` của bản `v1.0.0`).
2. Đặt file vào một thư mục riêng (ví dụ `D:\Roblox-Manager-Ds4n\`) để app lưu `accounts.dat`, `settings.json` và `theme.json` ngay cạnh file `.exe`.
3. Mở **`Roblox-Account-Manager-Ds4n.exe`** -> Kiểm tra đèn **`● Multi-Instance: BẬT`** màu xanh ở góc trên (nếu bạn lỡ mở Roblox trước khi mở app, chỉ cần bấm nút **`🔓 Đóng Roblox & Bật Khóa`** 1 lần).

### Cách 2: Tự biên dịch từ mã nguồn Rust
Yêu cầu: Windows 10/11 (64-bit) đã cài [Rust (`rustup`)](https://rustup.rs/).

```powershell
git clone https://github.com/ducanx1406/Roblox-Account-Manager-Ds4n.git
cd Roblox-Account-Manager-Ds4n

# Chạy bộ kiểm thử tự động (20 unit & integration tests)
cargo test

# Biên dịch file .exe tối ưu dung lượng (Release)
cargo build --release
```
File chạy hoàn chỉnh sẽ nằm tại: `target\release\Roblox-Account-Manager-Ds4n.exe`.

---

## 📖 Hướng Dẫn Chi Tiết Từng Phân Đoạn

Xem tài liệu hướng dẫn đầy đủ từ A–Z (cách hoạt động của từng module, hướng dẫn từng bước thêm acc, mở hàng loạt, chỉnh tốc độ Auto-Fill, đổi màu Custom Theme và xử lý sự cố) tại:
👉 **[docs/HUONG_DAN_CHI_TIET.md](docs/HUONG_DAN_CHI_TIET.md)**

---

## 🗂 Cấu Trúc Mã Nguồn

```text
Roblox-Account-Manager-Ds4n/
├── Cargo.toml                  # Cấu hình dự án Rust v1.0.0 & tối ưu LTO binary nhỏ gọn
├── src/
│   ├── main.rs                 # Khởi tạo cửa sổ, nạp font tiếng Việt Segoe UI & icon
│   ├── lib.rs                  # Khai báo các module cốt lõi & thông tin phiên bản Ds4n
│   ├── crypto.rs               # Mã hóa Windows DPAPI & giải mã / đóng gói RobloxCookies.dat
│   ├── models.rs               # Cấu trúc Account, kho lưu trữ mã hóa, bộ phân tích User:Pass & PlaceID
│   ├── multi_instance.rs       # Khóa nhân ROBLOX_singletonMutex + ROBLOX_singletonEvent & quản lý PID
│   ├── roblox.rs               # Dò tìm RobloxPlayerBeta.exe, tráo phiên RAII, SendInput Auto-Fill & API Server
│   ├── theme.rs                # Hệ thống Custom Theme 12 vùng màu, mã #HEX & 6 Preset mẫu
│   ├── app.rs                  # Giao diện chính 2 cột kiểu RAM + hàng đợi Mở Tất Cả Acc
│   └── dialogs.rs              # Các cửa sổ Thêm Acc, Theme Editor, Server List, Cài đặt & Giới thiệu
├── tests/
│   └── integration.rs          # Kiểm thử tích hợp toàn trình và khôi phục phiên sau sự cố
└── docs/
    ├── HUONG_DAN_CHI_TIET.md   # Hướng dẫn sử dụng & giải thích kỹ thuật chi tiết từng phân đoạn
    ├── specs/                  # Tài liệu đặc tả thiết kế hệ thống
    └── plans/                  # Kế hoạch triển khai kỹ thuật
```

---

## 📜 Giấy Phép & Ghi Công (License & Credits)

- Phát hành dưới giấy phép mã nguồn mở **[MIT License](LICENSE)** — Copyright (c) 2026 **Ds4n (Cao Duc An)**.
- Lấy cảm hứng bố cục quản lý từ *Roblox Account Manager* và cơ chế khóa đa tiến trình từ *MultiRoblox*, được thiết kế và viết lại mới 100% bằng Rust cho cộng đồng người chơi Việt Nam.
