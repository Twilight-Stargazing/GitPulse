# GitPulse

Trình quản lý **Git GUI trực quan** cho Windows 11, dành cho người mới: thao tác Git bằng **nút bấm** và **sơ đồ nhánh** thay vì gõ lệnh terminal.

> **Giai đoạn 3 (bản này):** ngoài các thao tác cơ bản (`status`, `diff`, `add/commit`, `log`, nhánh, `merge`, `push/pull/fetch`, `stash`), app đã có **clone, tag, rebase, cherry-pick, worktree, reflog, submodule**, **cấu hình remote/user**, **xử lý xung đột trực quan** (giữ của tôi/họ, tiếp tục/huỷ) và tạo **lối tắt Desktop** ngay trong app. Mở **nhiều repo thành nhiều tab**. App chạy **offline**, gọi `git.exe` có sẵn trên máy.

---

## 1. Tính năng nổi bật

- **Nhiều tab repo** (như tab trình duyệt): mở nhiều repo cùng lúc, mỗi tab hiện tên repo + nhánh, tự mở lại khi khởi động.
- **Thao tác Git thật:** xem thay đổi + diff, tick để stage/unstage, commit, xem sơ đồ commit thật, tạo/chuyển/gộp/rebase/xoá nhánh, push/pull/fetch, stash, clone, tag, cherry-pick, worktree, submodule, xem reflog & đưa nhánh về mốc bất kỳ. Chọn thư mục chưa phải repo → hỏi để `git init`.
- **Cửa sổ không viền** tự vẽ thanh tiêu đề (thu nhỏ / phóng to / đóng, kéo thả được).
- **Sidebar** trượt được (thu gọn/mở rộng), có thanh chỉ báo mục đang chọn chuyển động mượt.
- **6 màn hình chính**:
  1. **Thay đổi** — danh sách file (M/A/D/U), tick để stage, xem diff tô màu thêm/xóa, ô mô tả + nút **COMMIT**. Khi đang gộp/rebase/cherry-pick mà bị xung đột → hiện **banner** với nút *Tiếp tục/Huỷ*, mỗi file xung đột có nút *Giữ của tôi / Giữ của họ / Đã xong*.
  2. **Lịch sử** — **sơ đồ commit vẽ bằng SVG** (nhiều làn màu, đường merge cong, nút commit, nhãn nhánh/tag, HEAD nhịp thở). Bấm commit → panel chi tiết trượt từ phải (có *Cherry-pick*, *Đưa nhánh về đây…*).
  3. **Nhánh** — danh sách nhánh dạng thẻ + nút Tạo / Chuyển / Gộp / **Rebase** / Xoá.
  4. **Stash** — lưu tạm thay đổi, hiện lại / áp dụng / bỏ.
  5. **Công cụ** — Tag, Worktree, Submodule, Reflog.
  6. **Cài đặt** — Remote (thêm/sửa/xoá), Người dùng Git (`user.name`/`user.email`, local hoặc global), **tạo lối tắt Desktop**.
- **Command Palette** mở bằng `Ctrl+K`, có lọc và điều hướng bàn phím.
- **Thanh trạng thái** dưới cùng: nhánh hiện tại, số commit chờ đẩy/kéo, trạng thái đồng bộ, phiên bản.
- **Hiệu ứng**: màn hình chào logo vẽ nét, chuyển màn hình + stagger, sơ đồ vẽ dần, commit rơi + sóng lan, ripple, vầng sáng theo chuột, skeleton shimmer, toast/tooltip… (tôn trọng `prefers-reduced-motion`).

## 2. Yêu cầu môi trường

| Thành phần | Ghi chú |
|---|---|
| Windows 11 | WebView2 có sẵn trong hệ thống |
| Rust (rustup) | `cargo`, `rustc` — https://rustup.rs |
| Git for Windows | `git.exe` có trong PATH (app gọi trực tiếp để thao tác repo) |
| Tauri CLI | **Không bắt buộc.** Vì bundler Tauri đã tắt, `build.bat` dùng thẳng `cargo build --release` (không cần CLI). Chỉ cài khi muốn hot-reload: `cargo install tauri-cli --version "^2"` (cài rất ngốn RAM). |
| Inno Setup 6/7 | Tạo bộ cài. Máy này: `D:\file\Inno Setup 7\ISCC.exe` |
| PowerShell | Có sẵn (dùng để băm SHA-256 và ghi latest.json) |
| **RAM + page file** | Biên dịch Tauri khá ngốn bộ nhớ. Khuyến nghị **≥ 8 GB RAM** (và page file ≥ 8 GB). Máy 4 GB RAM / page file 4 GB sẽ báo lỗi `os error 1455: paging file is too small` khi `cargo build`. Cách chữa: tăng Virtual Memory trong *System Properties → Advanced → Performance → Virtual memory*, hoặc build trên máy khỏe hơn. |

## 3. Chạy thử khi phát triển

```bat
build.bat dev
```

hoặc chạy trực tiếp:

```bat
cd src-tauri
cargo run
```

Trong lúc dev, app mở ở màn chào (chưa có repo) → bấm **Chọn thư mục repo…** (hoặc nút `+` trên thanh tab) để mở repo thật. Nếu chọn thư mục chưa phải repo Git, app hỏi để `git init`. Mở thêm thư mục sẽ tạo thêm tab.

## 4. Build bộ cài

```bat
build.bat
```

Script sẽ lần lượt:

1. Kiểm tra `cargo` và `ISCC.exe`.
2. Đọc `version` từ `VERSION` rồi đồng bộ sang `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml` và bộ cài.
3. `cargo build --release -j <SO_JOB>` → tạo `src-tauri/target/release/gitpulse.exe` (mặc định `SO_JOB=1` cho máy ít RAM; đặt lớn hơn ở đầu `build.bat` nếu máy khỏe).
4. Gọi Inno Setup → tạo `dist/GitPulse-Setup-<version>.exe` (bộ cài tạo **mục GitPulse trong Start Menu** và **tick sẵn ô tạo lối tắt Desktop**; nếu bỏ tick, vẫn có thể tạo lối tắt sau trong màn *Cài đặt* của app).
5. Tự tính **SHA-256** (PowerShell `Get-FileHash`).
6. Tự ghi **`latest.json`**: version, ngày (ISO), tên file, kích thước, sha256, url, ghi chú.
7. In đường dẫn bộ cài + SHA-256 + nhắc việc cần upload.

> **Lưu ý ngôn ngữ bộ cài:** Inno Setup trên máy này **không có `Vietnamese.isl`**, nên bộ cài dùng **tiếng Anh** (mặc định).
> Nếu bạn có `Vietnamese.isl`, mở `installer/setup.iss`, bỏ chú thích dòng `Name: "vietnamese"...` trong `[Languages]` là xong (2 dòng cuối mục `[Languages]`).

### Phát hành bản mới (1 bước)

Sửa file **`VERSION`** (ví dụ `0.1.1`), lưu, rồi chạy `build.bat`. Không cần sửa version ở đâu khác — `build.bat` tự đồng bộ `tauri.conf.json`, `Cargo.toml` và truyền version cho bộ cài.

> URL phát hành (`BASE_URL`) đã đặt sẵn trong `build.bat` trỏ về GitHub Releases của repo này (`Twilight-Stargazing/GitPulse`).

## 5. Phát hành & cập nhật

1. Chạy `build.bat` → nhận `dist/GitPulse-Setup-<version>.exe` và `latest.json`.
2. Upload **cả hai** lên nơi phát hành (GitHub Releases: tạo tag, đính kèm file).
3. Cơ chế cập nhật (giai đoạn sau, xem `src-tauri/src/main.rs` hàm `check_update`):
   - Tải `latest.json` → so sánh `version` với bản đang chạy.
   - Có bản mới → tải bộ cài theo `installer.url`.
   - **Bắt buộc kiểm tra `installer.sha256`** khớp trước khi chạy bộ cài.

`latest.json` mẫu:

```json
{
  "version": "0.1.0",
  "releasedAt": "2026-01-01T00:00:00.0000000Z",
  "notes": ["Ban phat hanh 0.1.0 cua GitPulse"],
  "installer": {
    "fileName": "GitPulse-Setup-0.1.0.exe",
    "url": "https://.../GitPulse-Setup-0.1.0.exe",
    "sizeBytes": 12345678,
    "sha256": "ABCDEF..."
  }
}
```

## 6. Icon

Icon app lấy từ icon cam bạn cung cấp (ô bo góc, nền trong suốt), lưu ở `installer/icon-source.png` (**256×256**). Bộ icon đa kích thước **đã có sẵn** trong `src-tauri/icons/` (`32x32.png`, `128x128.png`, `128x128@2x.png`, `icon.png`, `icon.ico`) nên bạn **không cần** làm gì thêm để build.

Muốn đổi icon: thay `installer/icon-source.png` (nên ≥ 256×256) rồi sinh lại bộ icon. Cách chuẩn (cần `tauri-cli`):

```bat
cargo tauri icon installer\icon-source.png
```

## 7. Lộ trình các giai đoạn

- **Giai đoạn 1:** giao diện, hiệu ứng (đã xong).
- **Giai đoạn 2:** gắn lệnh git thật, **nhiều tab repo**, chọn/khởi tạo repo, stash (đã xong).
- **Giai đoạn 3 (nay):** clone, tag, rebase, cherry-pick, worktree, reflog, submodule, cấu hình remote/user, xử lý xung đột trực quan, tạo lối tắt Desktop (đã xong). Danh sách đầy đủ command xem `STRUCTURE.md` mục 4.
- **Giai đoạn 4:** cập nhật tự động thật (`check_update` — đọc `latest.json`, kiểm tra SHA-256), ký số, đa ngôn ngữ bộ cài.

## 8. Cấu trúc dự án

Xem chi tiết ở [`STRUCTURE.md`](STRUCTURE.md).
