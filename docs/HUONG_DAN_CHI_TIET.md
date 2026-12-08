# Hướng Dẫn Chi Tiết Từng Phân Đoạn — Roblox Account Manager • cre: Ds4n (`v2.0.0`)

Tài liệu này hướng dẫn chi tiết từng nút bấm trên nền **giao diện Roblox Account Manager truyền thống (`v2.0.0`)** kèm các tính năng bổ sung riêng cho người dùng Việt Nam (**MultiRoblox + Launch All + Không qua Web**).

---

## Tổng Quan Bố Cục Giao Diện Chuẩn RAM (`v2.0.0`)

- **Cột Trái:**
  - Bảng tài khoản nền tối `#191B20` với thanh tiêu đề trắng `Username | Alias | Description` và thanh nhóm màu xanh `Default ──────── ^` (bấm để thu gọn/mở rộng nhóm; hỗ trợ `Click`, `Ctrl+Click`, `Shift+Click`, `Ctrl+A` và `Nhấp đúp` để mở nhanh).
  - Hàng nút dưới cùng: **`[ Add Account ▾ ]`** • **`[ Remove ]`** • **`[ ] Hide Usernames`** • **`[ Launch Roblox ▾ ]`** (thay cho *Open Browser* cũ) • **`[ Launch All ]`** (mở đồng loạt tất cả tài khoản!).
- **Cột Phải (`270px` chuẩn RAM):**
  - Hàng trên cùng: Tên game tự nhận diện (ví dụ **`Blox Fruits`**) • Nút khóa đa nhiệm **`[ Multi: ON ]`** (nằm đúng vị trí nút `UWP` quen thuộc) • **`⚙`** (Settings) • **`♥`** (`cre: Ds4n`).
  - Cụm vào Server: `Place ID` + `🕒` (Lịch sử game gần đây) + `🔀` (Shuffle random server) + `Job ID` + `💾` (Lưu Place/Job riêng cho acc) + **`[ Join Server ]`** + **`[ Utilities ]`** (Server List).
  - Cụm theo dõi & chỉnh sửa: `Username` + **`[ Follow ]`** • `Alias` + **`[ Set Alias ]`** • `Description` + **`[ Set Description ]`** + **`[ Account Utilities ]`** (Sửa User/Pass, Nhóm, Auto-Fill, Làm mới phiên) • **`[ Edit Theme ]`** + **`[ Account Control ]`** (Quản lý các cửa sổ MultiRoblox đang chạy, Stop All & Nhật ký).

---

## Phân Đoạn 1: Khởi Động & Kích Hoạt Khóa Đa Cửa Sổ (Multi-Instance)

### Cách sử dụng
1. Mở **`Roblox-Account-Manager-Ds4n.exe`**.
2. Nhìn lên thanh tiêu đề trên cùng:
   - Nếu thấy **`● Multi-Instance: BẬT`** (màu xanh lá): Máy bạn đã sẵn sàng mở 2, 5, 10+ cửa sổ Roblox cùng lúc.
   - Nếu thấy **`● Multi-Instance: TẮT`** (màu đỏ): Nguyên nhân là **bạn đã mở Roblox trước khi mở phần mềm này**, nên Roblox đang giữ khóa đơn nhiệm của Windows. Chỉ cần bấm nút **`🔓 Đóng Roblox & Bật Khóa`** ngay bên cạnh — phần mềm sẽ đóng cửa sổ Roblox cũ và chiếm khóa đa nhiệm ngay lập tức.
3. Nhìn xuống góc dưới bên trái: Phần mềm tự động dò tìm `RobloxPlayerBeta.exe` (hỗ trợ cả bản cài Roblox chuẩn, Bloxstrap, Fishstrap, Voidstrap). Nếu bạn để Roblox ở ổ đĩa lạ, bấm vào dòng **`📂 Roblox Client:`** ở thanh dưới cùng để chọn file `RobloxPlayerBeta.exe`.

### Cơ chế hoạt động bên trong (`src/multi_instance.rs`)
- Bình thường Roblox kiểm tra 2 đối tượng nhân Windows là `ROBLOX_singletonMutex` và `ROBLOX_singletonEvent`. Nếu cửa sổ thứ 2 thấy `ROBLOX_singletonEvent` tồn tại dưới dạng *Event*, nó sẽ ra lệnh tắt cửa sổ thứ 1.
- Phần mềm giữ cả 2 tên này dưới dạng **Mutex** với quyền `D:(A;;GA;;;WD)` suốt thời gian app mở, khiến mọi cửa sổ Roblox mới đều mở độc lập mà không tắt cửa sổ cũ. Khi bạn tắt phần mềm, khóa tự động nhả sạch.

---

## Phân Đoạn 2: Thêm Tài Khoản Mà Không Cần Vào Web `roblox.com`

Vì `www.roblox.com` không truy cập được trên IP Việt Nam, nút **`➕ Thêm Acc`** cung cấp **4 phương thức hoàn toàn không dùng trình duyệt**:

### Cách 1 — Nhập `User:Pass` (1 tài khoản)
1. Bấm **`➕ Thêm Acc`** → Chọn tab **`1. Nhập User:Pass`**.
2. Điền `Username`, `Password`, và tùy chọn `Alias` (biệt danh như *Farm Chính*), `Nhóm` (ví dụ `001 Blox Fruits`), `Ghi chú`.
3. Bấm **`🚀 Lưu & Mở Roblox Đăng Nhập Ngay`** (hoặc **`💾 Lưu vào danh sách`** để mở sau):
   - App tạm ẩn phiên cũ trên máy, bật `RobloxPlayerBeta.exe -app` lên màn hình đăng nhập.
   - Sau ~3.5 giây khi giao diện đăng nhập tải xong, app **tự động click vào ô Username, gõ Username → nhấn Tab → gõ Password → nhấn Enter**!
   - *(Lưu ý nhỏ: Trong khoảng 2 giây app đang tự động gõ lần đầu tiên, bạn không rê/bấm chuột. Nếu mạng chậm làm Roblox hiện ô đăng nhập trễ, bạn có thể chuột phải vào tài khoản chọn **`⌨ Gõ User:Pass vào cửa sổ đang mở`** hoặc chỉnh tăng thời gian chờ trong **`⚙ Cài đặt`**).*
   - Ngay khi vào được màn hình chính Roblox (kể cả khi bạn vừa giải xong Captcha hoặc nhập mã 2FA 1 lần), phần mềm **tự động bắt và lưu phiên đăng nhập (`RobloxCookies.dat`)** vào tài khoản đó (trạng thái đổi từ `⌨ User:Pass` sang **`🔑 Sẵn phiên`**).
   - **Từ lần mở thứ 2 trở đi:** Mở tài khoản này sẽ **vào thẳng bên trong acc đã đăng nhập sẵn**, không cần gõ mật khẩu hay vượt Captcha nữa!

### Cách 2 — Nhập Hàng Loạt `User:Pass` (Bulk Import)
1. Bấm **`➕ Thêm Acc`** → Chọn tab **`2. Hàng loạt User:Pass`**.
2. Điền tên `Nhóm gán chung` (ví dụ: `Acc Phụ`).
3. Dán danh sách nhiều dòng theo mẫu `taikhoan:matkhau` hoặc `taikhoan|matkhau` (mật khẩu có chứa dấu `:` vẫn được giữ nguyên chính xác).
4. Bấm **`➕ Nhập N Tài Khoản`**.

### Cách 3 — Mở Cửa Sổ Roblox Trắng Tự Bắt Tài Khoản (Chuẩn MultiRoblox)
- Dành cho tài khoản đăng nhập bằng **Quick Login (mã nhanh từ điện thoại)**, **Passkey**, hoặc khi bạn muốn tự gõ tay trực tiếp trên Roblox:
1. Bấm nút **`🪟 Mở Roblox Trắng`** ở góc dưới (hoặc tab **`3. Mở Roblox Trắng Đăng Nhập`**).
2. Cửa sổ Roblox mới mở ra ở màn hình Login trắng (các cửa sổ đang treo game khác vẫn chạy bình thường).
3. Bạn đăng nhập tài khoản trên cửa sổ Roblox đó → App tự động nhận diện `Username` + `UserID` + lưu luôn phiên vào danh sách!

### Cách 4 — Hút Ngay Acc Đang Đăng Nhập Sẵn Trên Máy
- Nếu trên máy bạn trước đó đã đăng nhập sẵn 1 nick trong ứng dụng Roblox, chỉ cần bấm nút **`⚡ Hút Acc Trên Máy`** ở thanh dưới bảng tài khoản → Nick đó được thêm vào danh sách kèm trạng thái **`🔑 Sẵn phiên`** trong 1 giây!

---

## Phân Đoạn 3: Mở 1 Acc, Mở Theo Nhóm & Nút "MỞ TẤT CẢ ACC"

1. **Mở nhanh 1 tài khoản:** Nhấp đúp chuột (Double-click) vào dòng tài khoản, hoặc tích chọn rồi bấm **`▶ Mở Acc Đã Chọn`**.
2. **Mở nguyên 1 nhóm:** Khi bật `☑ Chia nhóm`, bấm nút nhỏ **`Mở nhóm này`** ngay cạnh tiêu đề nhóm.
3. **Mở đồng loạt toàn bộ danh sách (`🚀 MỞ TẤT CẢ ACC`):**
   - Bấm nút màu nổi bật **`🚀 MỞ TẤT CẢ ACC (N)`** ở dưới cùng cột trái.
   - Phần mềm chạy hàng đợi ngầm (giao diện vẫn mượt, không bị đơ):
     - Lần lượt nạp phiên của từng tài khoản → mở `RobloxPlayerBeta.exe` → đợi cửa sổ đó nhận xong phiên đăng nhập → đếm ngược (mặc định `4 giây`, chỉnh được trong `⚙ Cài đặt`) → mở tiếp tài khoản kế tiếp cho tới hết danh sách!
     - Nếu trong danh sách có tài khoản mới chưa có phiên (`⌨ User:Pass`), hàng đợi sẽ tự điền `User:Pass` và đợi tài khoản đó đăng nhập xong rồi mới chuyển sang tài khoản tiếp theo.
     - Bạn có thể bấm nút **`⏹ Dừng`** trên thanh tiến trình bất cứ lúc nào để dừng mở tiếp.

---

## Phân Đoạn 4: Vào Thẳng Game (`Place ID` / `Job ID` / `VIP Server` / `Server List`)

Ở khung bên phải **`🎮 VÀO GAME / SERVER (TRỰC TIẾP)`**:
1. **Ô `Place ID / Link`:** Nhập mã số game (ví dụ `2753915549` cho Blox Fruits) **hoặc dán thẳng đường link game / link VIP Server** — phần mềm tự tách `Place ID` và mã `linkCode`!
2. **Ô `Job ID / VIP`:**
   - Để trống nếu muốn vào server công khai bất kỳ.
   - Dán `Job ID` nếu muốn gom tất cả tài khoản phụ vào **cùng 1 server** với tài khoản chính.
   - Hoặc bấm nút **`🌐 Server`** (hay **`🌐 Server List`** trên thanh đầu trang) để xem danh sách server công khai đang mở kèm số người chơi, `Ping (ms)`, `FPS` rồi bấm **`Chọn`** / **`▶ Vào`**.
3. **Gán game riêng cho từng acc:** Nếu muốn Acc A vào game 1 còn Acc B vào game 2, tích chọn Acc A → nhập Place ID → bấm **`💾 Lưu vào Acc`**.
4. Bấm **`▶ Join Server (Đã chọn)`** hoặc **`🚀 Join Server (TẤT CẢ)`** để mở thẳng vào game mà không cần mở trình duyệt web!

---

## Phân Đoạn 5: Quản Lý Thông Tin, Giấu Tên & Theo Dõi Cửa Sổ Đang Chạy

- **Đặt Alias / Nhóm / Ghi chú:** Chọn 1 hoặc nhiều tài khoản → sửa ở khung **`👤 QUẢN LÝ TÀI KHOẢN ĐANG CHỌN`** bên phải → bấm `Lưu Alias`, `Đặt Nhóm` hoặc `💾 Lưu Ghi chú`.
  - *Mẹo sắp xếp nhóm giống RAM gốc:* Đặt tên nhóm bắt đầu bằng số như `001 Acc Chính`, `002 Acc Farm` — phần mềm sẽ sắp thứ tự theo số `001` → `002` nhưng tự ẩn con số đi, chỉ hiển thị đẹp là `Acc Chính`, `Acc Farm`!
- **Chế độ Stream / Chụp màn hình:** Tích **`☑ Ẩn tên`** ở dưới bảng để che toàn bộ Username thành `*********`.
- **Menu Chuột Phải:** Nhấp chuột phải vào bất kỳ tài khoản nào để mở nhanh menu: *Mở Roblox*, *Vào Place ID*, *Gõ lại User:Pass*, *Làm mới phiên*, *Sao chép Username / Password / User:Pass / UserID*, *Chuyển nhóm*, *Xóa*.
- **Quản lý cửa sổ đang chạy (`🖥 CỬA SỔ ROBLOX ĐANG CHẠY`):**
  - Hiển thị trực tiếp số thứ tự `#1, #2...`, mã tiến trình `PID`, **tên tài khoản tương ứng của cửa sổ đó**, và thời gian đã treo (`Uptime`).
  - Bấm **`✖ Đóng`** để tắt riêng 1 cửa sổ cụ thể, hoặc bấm **`🛑 Đóng Tất Cả (Stop All)`** để tắt toàn bộ Roblox trong 1 cú nhấp.

---

## Phân Đoạn 6: Đổi Màu Giao Diện (Custom Theme Editor)

1. Bấm nút **`🎨 Custom Theme`** ở góc phải thanh trên cùng.
2. **Chọn nhanh 1 trong 6 bộ Theme dựng sẵn:**
   - `Ds4n Cyber Dark` (Mặc định — Xanh dương hiện đại trên nền đen tuyền)
   - `RAM Classic Dark Orange` (Đen viền cam cổ điển đúng chất Roblox Account Manager)
   - `MultiRoblox Midnight` (Xanh ngọc lục bảo trên nền tối MultiRoblox)
   - `Catppuccin Mocha` (Tím Pastel dịu mắt)
   - `Emerald Matrix` (Xanh lá Matrix)
   - `Clean Light` (Giao diện sáng tinh gọn)
3. **Tự phối màu riêng theo cá tính:**
   - Bấm vào ô màu cạnh bất kỳ thành phần nào (*Nền cửa sổ, Nền khung, Bảng Acc, Chữ bảng Acc, Màu nhấn Accent, Nút bấm, Ô nhập liệu, Đường viền*) để kéo vòng tròn màu RGB, **hoặc gõ trực tiếp mã màu `#RRGGBB`** (ví dụ `#FF3366`).
   - Kéo thanh **`Bo góc`** từ `0px` (vuông sắc cạnh kiểu RAM cũ) tới `16px` (bo tròn mềm mại).
   - Mọi thay đổi áp dụng trực tiếp ngay lập tức và tự động lưu vào `theme.json`!

---

## Phân Đoạn 7: Bảo Mật Dữ Liệu & Khắc Phục Sự Cố Thường Gặp

- **Dữ liệu của tôi lưu ở đâu, có an toàn không?**
  - Mật khẩu và phiên đăng nhập lưu trong file `accounts.dat` đặt ngay cạnh file `.exe`.
  - File này được mã hóa nhị phân bằng **Windows DPAPI (`CryptProtectData`)** gắn chặt với khóa người dùng Windows trên máy bạn — mở bằng Notepad chỉ thấy dữ liệu mã hóa, kể cả người khác copy file `accounts.dat` sang máy tính khác cũng **không thể giải mã được**.
- **Xử lý khi Auto-Fill lần đầu bấm lệch ô Username:**
  - Mở **`⚙ Cài đặt`**, điều chỉnh nhẹ 2 thanh trượt **`Tọa độ ô Username X`** (mặc định `0.50` = chính giữa chiều ngang cửa sổ) và **`Tọa độ ô Username Y`** (mặc định `0.41`). Hoặc đơn giản hơn: tự đăng nhập tay 1 lần duy nhất — ngay khi vào được acc, phần mềm đã lưu phiên `🔑 Sẵn phiên` nên vĩnh viễn về sau không cần Auto-Fill cho acc đó nữa!
- **Xử lý khi phiên đăng nhập lâu ngày hết hạn:**
  - Chuột phải vào tài khoản đó → chọn **`🔄 Mở Roblox đăng nhập lại (Làm mới phiên)`** → đăng nhập lại trên cửa sổ Roblox để cập nhật phiên mới.
