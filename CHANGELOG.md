# Changelog — GitPulse

<!-- Ghi thay đổi mới ở TRÊN CÙNG (mới nhất trước). Đăng update xong thì xoá hết nội dung, để lại khung này. -->

## [Chưa phát hành]

### Ngày 11/12/2026 — Một nguồn version, tự đồng bộ khi build, đẩy mã nguồn lên GitHub
- **Một nguồn version:** thêm file `VERSION` (nguồn duy nhất); `build.bat` đọc file này rồi gọi `scripts/sync-version.ps1` để đồng bộ sang `src-tauri/tauri.conf.json` và `src-tauri/Cargo.toml`. Đổi version chỉ cần sửa `VERSION`.
- **Bộ cài nhận version từ `build.bat`:** `installer/setup.iss` dùng `#ifndef MyAppVersion` + giá trị mặc định, `build.bat` truyền `/DMyAppVersion=<version>` — không còn hardcode `0.1.0` trong `.iss` (trước đây đổi version dễ bị lệch làm build không tìm thấy bộ cài).
- **`build.bat`:** `BASE_URL` trỏ đúng repo `Twilight-Stargazing/GitPulse`.
- **Thêm `.gitignore`** (bỏ `dist/`, `src-tauri/target/`, `src-tauri/gen/`, `*.exe`, `*.msi`…).
- **Đẩy mã nguồn lên GitHub** (`Twilight-Stargazing/GitPulse`, nhánh `main`).

### Ngày 10/12/2026 — Sửa lệch sơ đồ nhánh, sơ đồ liền mạch qua trang, lối tắt Start Menu
- **Sửa lệch nút commit với dòng commit (lỗi gốc là CSP):** Tauri tự chèn `nonce` vào `style-src` của CSP, mà theo chuẩn CSP thì khi có `nonce` thì `'unsafe-inline'` **bị bỏ qua** → mọi inline `style` trong markup bị trình duyệt chặn. Hàng commit mất `height:46px` nên cao đúng 33,3px, khiến tâm nút commit lệch dần so với dòng chữ (tới hàng 28 lệch gần 350px). Đã tắt việc chèn nonce cho `style-src` (`dangerousDisableAssetCspModification: ["style-src"]`) → hàng commit cao đúng 46px, nút commit khớp dòng chữ (<1px) trên mọi hàng. **Phải build lại bản release** vì CSP được nhúng lúc biên dịch.
- **Sơ đồ nhánh liền mạch qua mốc nối trang:** trước đây làn được tính riêng cho từng trang nên sơ đồ đứt đoạn khi sang trang. Nay `git_log_graph` chạy thêm một lệnh git nhẹ (chỉ `%h %p`) trên **toàn bộ lịch sử** để tính làn toàn cục rồi áp vào các commit của trang — làn giữ nguyên giữa các trang mà vẫn nạp chi tiết từng trang cho nhanh.
- **Lối tắt Start Menu:** thêm command `create_start_menu_shortcut` và nút **Tạo lối tắt Start Menu** trong màn *Cài đặt* — tạo `GitPulse.lnk` trong `%APPDATA%\Microsoft\Windows\Start Menu\Programs` để GitPulse hiện trong danh sách ứng dụng của Windows (giống cách "Focus Wind" làm). Windows chặn ghim vào Start Menu bằng lệnh, nên đây là cách đưa app vào Start Menu.

### Ngày 10/12/2026 — Khung cửa sổ gốc, hộp thoại trong app, đẩy lên GitHub
- **Dùng khung cửa sổ gốc của Windows:** bật `decorations` (nút thu nhỏ / phóng to / tắt do Windows vẽ) cho mọi màn, kể cả màn chào; bỏ thanh tiêu đề và 3 nút tự vẽ. Tab repo chuyển xuống thanh tab riêng bên dưới khung gốc.
- **Hộp thoại trong app:** thay toàn bộ hộp thoại `prompt()`/`confirm()` của trình duyệt (kiểu "tauri.localhost says") bằng hộp thoại tự vẽ (nhập liệu / chọn / xác nhận) — dùng cho clone, nhánh, tag, stash, worktree, submodule, đưa nhánh về mốc, remote. Không còn hộp thoại xấu, không chặn.
- **Đẩy lên GitHub kèm Release:** màn *Công cụ* có mục **GitHub** — đẩy nhánh hiện tại, tạo tag, tạo Release với tên + mô tả, chọn **Latest / Pre-release / Không**, tuỳ chọn **đính kèm file** (ví dụ bộ cài). Dùng `curl.exe` gọi GitHub REST API, token lưu cục bộ trên máy. Có nút **Tạo token trên GitHub…** mở thẳng trang tạo Personal Access Token (điền sẵn quyền `repo`) và nút **Dán token đã có** (đọc clipboard điền vào ô token).
- **Sửa lỗi không tắt được tab:** nút `×` đọc sai chỉ số tab (`data-close` nằm trên nút chứ không phải thẻ tab) nên luôn xoá tab đầu; nay đóng đúng tab được bấm.
- **Sửa lệch sơ đồ nhánh:** nút commit trước đây căn giữa cả hàng 2 dòng (mô tả + hash) nên trông lệch với dòng chữ; nay căn thẳng tâm dòng **mô tả** commit.
- **Chống lẫn dữ liệu khi đổi tab nhanh:** kết quả nạp của tab cũ bị bỏ qua nếu đã chuyển sang tab khác.

### Ngày 10/12/2026 — Tăng tốc thao tác + phân trang lịch sử
- **Bỏ thời gian chờ vô ích khi chuyển màn:** trước đây màn hình nạp dữ liệu xong rồi mới hiện skeleton và đợi thêm 380–640 ms; nay skeleton hiện **song song trong lúc nạp** (chờ tối thiểu 120 ms để kịp thấy). Mỗi lần chuyển màn nhanh hơn ~0,5 giây.
- **Commit nhanh hơn:** giảm thời gian chờ cứng trước khi mở sơ đồ từ 500 ms xuống 150 ms.
- **Chạy lệnh git song song:** `git_status` (status + 2 lệnh diff) và `git_log_graph` (log + đếm commit) giờ chạy các lệnh git **cùng lúc** trong luồng riêng thay vì lần lượt — mỗi thao tác bớt 1–2 lần mở tiến trình git (mở tiến trình là phần chậm nhất trên Windows).
- **Phân trang lịch sử:** màn *Lịch sử* chỉ nạp 1000 commit mỗi trang (trước đây nạp hết rồi vẽ hết — repo nhiều commit sẽ rất chậm). Có nút **‹ Trước / Sau ›** và nhãn **Trang N/M** ở đầu màn; tự ẩn khi repo ≤ 1000 commit. Commit mới luôn nằm ở trang 1.
- **Chip nhãn trong danh sách commit** (HEAD/tag/tên nhánh) thu chiều cao bằng dòng chữ (`line-height:1`, bỏ đệm dọc, bo góc nhỏ lại).
- Thêm test phân trang cho `git_log_graph`; cập nhật `STRUCTURE.md`.

### Ngày 10/12/2026 — Giai đoạn 3 (tính năng git đầy đủ)
- **Thêm lối tắt Desktop + Start Menu:** bộ cài Inno Setup tạo mục **GitPulse trong Start Menu** và **tick sẵn** ô "Create a desktop shortcut"; thêm nút **Tạo lối tắt Desktop** trong màn *Cài đặt* của app (dùng cùng tên `GitPulse.lnk` nên không tạo biểu tượng trùng).
- **Clone repo:** command `git_clone` + nút "Nhân bản repo (clone)…" ở màn chào và Command Palette.
- **Tag:** màn *Công cụ* — xem/tạo (nhẹ & chú thích)/xoá tag.
- **Worktree / Submodule / Reflog:** màn *Công cụ* — thêm/xoá worktree; thêm/cập nhật/xoá submodule; xem reflog và đưa nhánh về mốc bất kỳ (reset soft/mixed/hard).
- **Rebase / Cherry-pick / Reset:** nút *Rebase* trên thẻ nhánh; *Cherry-pick* và *Đưa nhánh về đây…* trong chi tiết commit.
- **Xử lý xung đột trực quan:** banner "đang gộp/rebase/cherry-pick" với nút *Tiếp tục/Huỷ*; mỗi file xung đột có nút *Giữ của tôi / Giữ của họ / Đã xong*. Đặt `GIT_EDITOR=true` + `GIT_SEQUENCE_EDITOR=true` để git không mở editor làm treo app.
- **Cấu hình trong app:** màn *Cài đặt* quản lý remote (thêm/sửa URL/xoá) và `user.name`/`user.email` (local hoặc `--global`).
- **Sửa lỗi quan trọng:** các command Rust nhận tham số `repo` nhưng UI lại gọi `repoPath` → mọi lệnh git thất bại âm thầm (UI rơi về dữ liệu mẫu). Đã đồng bộ UI sang `repo`.
- Thêm test cho tag/reflog/worktree/remote và trạng thái xung đột (`U`); cập nhật `README.md` + `STRUCTURE.md`.

### Ngày 10/12/2026
- **Gắn lệnh Git thật vào backend:** thay các stub bằng `std::process::Command` gọi `git.exe` (24 lệnh: status, diff, stage/unstage/discard, commit, undo, log đồ thị, show commit, nhánh, checkout/tạo/xoá/gộp, push/pull/fetch, stash). Ẩn cửa sổ console, đặt `GIT_TERMINAL_PROMPT=0`.
- **Nhiều repo dạng tab** (như tab trình duyệt): mở nhiều repo cùng lúc, mỗi tab hiện tên repo + nhánh; danh sách tab lưu vào `localStorage` và tự mở lại khi khởi động.
- **Mở/khởi tạo repo:** hộp thoại chọn thư mục (`tauri-plugin-dialog`); thư mục chưa phải repo → hỏi rồi `git init`.
- **Màn Stash** hoạt động thật: lưu tạm, áp dụng, hiện lại (pop), bỏ.
- **Push / Pull / Fetch** trên thanh trạng thái và Command Palette; **Chọn tất cả**, **Hoàn tác commit cuối**.
- Sơ đồ commit tính làn (lane) trong Rust; panel chi tiết lấy từ `git show`.
- Sửa `build.bat`: đọc `version` từ `tauri.conf.json` (bỏ pipe trong `for /f` gây lỗi PowerShell).
- Cập nhật `README.md` và `STRUCTURE.md` theo thực tế.
