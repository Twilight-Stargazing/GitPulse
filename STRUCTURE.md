# STRUCTURE.md — Cấu trúc & quy ước dự án GitPulse

Tài liệu này mô tả cây thư mục, vai trò từng file, luồng dữ liệu, danh sách command backend, các khối chính của `index.html`, design tokens, danh sách animation, và cách các màn hình gắn lệnh git thật (giai đoạn 2).

---

## 1. Cây thư mục

```
GitPulse/
├─ src-tauri/
│  ├─ src/main.rs            # DUY NHẤT 1 file backend Rust (command git thật)
│  ├─ Cargo.toml             # khai báo package, deps (tauri, tauri-plugin-dialog, serde), profile release
│  ├─ build.rs               # tauri_build::build()
│  ├─ tauri.conf.json        # cấu hình app: cửa sổ, CSP, bundle, withGlobalTauri
│  ├─ capabilities/default.json  # quyền cửa sổ + dialog (chọn thư mục)
│  └─ icons/                 # bộ icon (sinh bằng `cargo tauri icon`)
├─ ui/
│  └─ index.html             # DUY NHẤT 1 file UI: HTML + <style> + <script>
├─ installer/
│  ├─ setup.iss              # script Inno Setup 7
│  └─ icon-source.png        # ảnh nguồn icon 256×256 (icon cam, nền trong suốt)
├─ dist/                     # đầu ra của build.bat: GitPulse-Setup-<version>.exe
├─ scripts/
│  └─ sync-version.ps1       # đồng bộ VERSION -> tauri.conf.json + Cargo.toml
├─ build.bat                 # build + đóng gói + SHA-256 + ghi latest.json
├─ VERSION                   # Phiên bản app (nguồn duy nhất — sửa ở đây)
├─ latest.json               # thông tin bản cập nhật (build.bat tự điền)
├─ README.md                 # hướng dẫn tiếng Việt
├─ CHANGELOG.md              # ghi thay đổi mới (mới nhất ở trên) để đăng update
└─ STRUCTURE.md              # file này
```

> **Quy ước:** không tách thêm file `.js`/`.css`/`.rs`. Nếu file dài, chia bằng comment tiêu đề `// ===== SECTION: … =====` (Rust) hoặc `/* ===== SECTION: … ===== */` (trong `<style>`/`<script>`).

---

## 2. Vai trò từng file

| File | Vai trò |
|---|---|
| `src-tauri/src/main.rs` | Toàn bộ backend: helper chạy git (`git()` / `git_trim()`), các command `git_*`, entry point `main()` (đăng ký plugin dialog), test. |
| `tauri.conf.json` | `productName`, `version` (đồng bộ từ `VERSION` khi build), `identifier`, cửa sổ `main` (decorations: true — dùng khung gốc Windows), CSP chặt, `withGlobalTauri: true`, cấu hình bundle. |
| `capabilities/default.json` | Quyền cho cửa sổ `main`: điều khiển cửa sổ và `dialog:default` (hộp thoại chọn thư mục/tệp). |
| `ui/index.html` | Toàn bộ giao diện: nhiều tab repo, 6 màn hình (Thay đổi / Lịch sử / Nhánh / Stash / Công cụ / Cài đặt), hiệu ứng. Gọi backend qua `window.__TAURI__.core.invoke`; mở hộp thoại chọn thư mục qua `window.__TAURI__.dialog.open`. Khi mở bằng trình duyệt thường (không có `__TAURI__`) thì chạy chế độ xem trước dùng dữ liệu mẫu. |
| `installer/setup.iss` | Đóng gói exe thành bộ cài, cài theo người dùng (`%LocalAppData%\Programs\GitPulse`), không cần admin. Tạo mục **Start Menu** (`{group}`) và **tick sẵn** lối tắt Desktop (`desktopicon`). Nhận version từ `build.bat` qua `/DMyAppVersion`. |
| `build.bat` | Điều phối build & phát hành: đọc `VERSION` → `scripts\sync-version.ps1` (đồng bộ `tauri.conf.json` + `Cargo.toml`) → `cargo build --release -j <SO_JOB>` → ISCC → SHA-256 → `latest.json`. Không cần `tauri-cli`. |
| `VERSION` | Phiên bản app (nguồn duy nhất). Sửa file này rồi chạy `build.bat`; không cần sửa version ở nơi khác. |
| `latest.json` | Metadata cập nhật; app sẽ đọc file này ở giai đoạn cập nhật tự động. |

---

## 3. Luồng dữ liệu

```
┌──────────────┐   invoke("git_status" | "git_log_graph" | …)   ┌───────────────────────┐
│ ui/index.html│ ─────────────────────────────────────────────► │ src-tauri/src/main.rs │
│ (WebView2)   │ ◄───────────────────────────────────────────── │ command git_* → `git` │
└──────┬───────┘        JSON (đúng hình dạng mảng dữ liệu)       └───────────┬───────────┘
       │                                                                     │
       │ dialog.open({directory:true}) → đường dẫn thư mục                    │ std::process::Command
       ▼                                                                     ▼
  tauri-plugin-dialog                                              git.exe (ẩn console, Prompt=0)

Cửa sổ: JS (window.__TAURI__.window.getCurrentWindow()) → capability → Tauri window API
```

- Mỗi repo mở thành một **tab** trong `REPOS` (UI); mọi command git nhận `repo` (đường dẫn repo của tab đang active). Danh sách tab lưu ở `localStorage` (`gitpulse.tabs`) và mở lại khi khởi động.
- Dữ liệu trả về giữ **đúng hình dạng** các mảng cũ (`CHANGES`, `COMMITS`, `BRANCHES`) để hàm render ít phải sửa.
- **Chế độ xem trước:** nếu không có `window.__TAURI__` (mở file bằng trình duyệt), app dùng dữ liệu mẫu có sẵn và chặn mọi thao tác ghi.

---

## 4. Command backend (`src-tauri/src/main.rs`)

Helper dùng chung: `git(repo, args)` — chạy `git` (ẩn cửa sổ console, `GIT_TERMINAL_PROMPT=0`, trả lỗi chính là stderr) và `git_trim(...)`.

| Command | Trạng thái | Lệnh git |
|---|---|---|
| `get_app_info() -> {name, version, app_id}` | ✅ Thật | hiển thị version, app_id = GUID Inno. |
| `check_update() -> {status, message, current_version}` | 🟡 Stub | `TODO(update)`: tải latest.json → so version → tải bộ cài → kiểm tra SHA-256 → chạy. |
| `git_open(path)` | ✅ | `rev-parse --show-toplevel` + nhánh → `{is_repo, path, name, branch}`. |
| `git_init(path)` | ✅ | `git init` — "thêm thư mục thành repo". |
| `git_status(repo)` | ✅ | `status --porcelain=v1 -z` + `diff --numstat` (staged/unstaged). |
| `git_diff(repo, path, staged)` | ✅ | `diff [--cached] -- <path>`. |
| `git_stage(repo, paths)` | ✅ | `add -- <paths>`. |
| `git_unstage(repo, paths)` | ✅ | `restore --staged -- <paths>` (dự phòng `rm --cached` khi chưa có commit đầu). |
| `git_discard(repo, paths)` | ✅ | `restore -- <paths>`. |
| `git_commit(repo, message)` | ✅ | `commit -m <message>`. |
| `git_undo(repo)` | ✅ | `reset --soft HEAD~1`. |
| `git_log_graph(repo, offset?, limit?)` | ✅ | `log HEAD --branches --tags --remotes --date-order --skip=<offset> --max-count=<limit>` (mặc định 1000 commit/trang); đếm tổng commit song song bằng `rev-list --count`; **làn tính trên toàn bộ lịch sử** (log nhẹ `%h %p` chạy song song + `lane_map`/`assign_lanes`) rồi áp vào từng commit của trang → sơ đồ liền mạch qua mốc nối trang. Trả `{ total, commits }`. |
| `git_show_commit(repo, id)` | ✅ | `show --numstat --format=…`. |
| `git_branches(repo)` | ✅ | `for-each-ref refs/heads` (+ ahead/behind). |
| `git_checkout(repo, branch)` | ✅ | `switch <branch>` (dự phòng `checkout`). |
| `git_create_branch(repo, name)` | ✅ | `switch -c <name>`. |
| `git_delete_branch(repo, name)` | ✅ | `branch -d <name>`. |
| `git_merge(repo, branch)` | ✅ | `merge --no-edit <branch>`. |
| `git_push(repo)` | ✅ | `push`. |
| `git_pull(repo)` | ✅ | `pull --ff-only`. |
| `git_fetch(repo)` | ✅ | `fetch --all --prune`. |
| `git_stash_list(repo)` | ✅ | `stash list`. |
| `git_stash_push(repo, message)` | ✅ | `stash push [-m <message>]`. |
| `git_stash_apply(repo, index, pop)` | ✅ | `stash pop` / `stash apply stash@{index}`. |
| `git_stash_drop(repo, index)` | ✅ | `stash drop stash@{index}`. |
| `git_clone(url, dir)` | ✅ | `clone <url> .` (tạo thư mục đích nếu chưa có). |
| `git_tags(repo)` | ✅ | `for-each-ref refs/tags` → `{name, kind, hash, date, msg}`. |
| `git_tag_create(repo, name, message)` | ✅ | `tag <name>` / `tag -a <name> -m <message>`. |
| `git_tag_delete(repo, name)` | ✅ | `tag -d <name>`. |
| `git_rebase(repo, onto)` | ✅ | `rebase <onto>`. |
| `git_cherry_pick(repo, id)` | ✅ | `cherry-pick <id>`. |
| `git_op_state(repo)` | ✅ | dò `.git/MERGE_HEAD`, `rebase-merge\|rebase-apply`, `CHERRY_PICK_HEAD` → `{op, conflicted, can_continue}`. |
| `git_op_continue(repo)` / `git_op_abort(repo)` | ✅ | `rebase\|cherry-pick --continue\|--abort`, `commit --no-edit` / `merge --abort`. |
| `git_resolve(repo, path, side)` | ✅ | `checkout --ours\|--theirs -- <path>` rồi `add`. |
| `git_mark_resolved(repo, path)` | ✅ | `add -- <path>` (file tự sửa tay xong). |
| `git_worktrees(repo)` | ✅ | `worktree list --porcelain`. |
| `git_worktree_add(repo, path, branch)` / `git_worktree_remove(repo, path)` | ✅ | `worktree add …` / `worktree remove …`. |
| `git_reflog(repo)` | ✅ | `reflog --format=%h%gd%gs%cd`. |
| `git_reset(repo, id, mode)` | ✅ | `reset --soft\|--mixed\|--hard <id>`. |
| `git_submodules(repo)` | ✅ | `submodule status` (không có submodule → mảng rỗng). |
| `git_submodule_add/update/remove(…)` | ✅ | `submodule add <url> <path>` / `update --init --recursive [-- <path>]` / `deinit -f` + `rm -f`. |
| `git_remotes(repo)` | ✅ | `remote -v` → `{name, url}`. |
| `git_remote_add/set_url/remove(…)` | ✅ | `remote add\|set-url\|remove`. |
| `git_config_get(repo, key, global)` / `git_config_set(repo, key, value, global)` | ✅ | `config [--global] --get <key>` / `config [--global] <key> <value>` (chưa đặt → rỗng). |
| `github_release(repo, token, tag, name, body, prerelease, latest, asset)` | ✅ | `git push <remote> HEAD` + tạo/push tag, rồi `curl.exe` gọi `POST /repos/{owner}/{repo}/releases` (kèm upload file nếu có). Trả `{output, release_url}`. |
| `open_url(url)` | ✅ | `cmd /c start "" <url>` mở URL bằng trình duyệt mặc định (chỉ nhận http/https). |
| `paste_clipboard()` | ✅ | PowerShell `Get-Clipboard -Raw` đọc text clipboard (nút "Dán token đã có"). |
| `create_desktop_shortcut()` | ✅ | PowerShell `WScript.Shell` tạo `GitPulse.lnk` ngoài Desktop (cùng tên với bộ cài). |
| `create_start_menu_shortcut()` | ✅ | PowerShell `WScript.Shell` tạo `GitPulse.lnk` trong `%APPDATA%\Microsoft\Windows\Start Menu\Programs` (cùng logic `create_desktop_shortcut`). |

- Hằng số: `APP_ID = "8F3C1A72-4B6E-4D9A-9C51-7E2B0A5D6F13"` — **dùng chung** với `installer/setup.iss`.
- Tham số từ JS dùng camelCase (`repo`, `index`, `pop`, `mode`, `global`) — Tauri tự ánh xạ sang snake_case tương ứng của Rust (ví dụ `repo` → `repo`, `repoPath` → `repo_path`). **Lưu ý:** tên ở JS phải khớp tên tham số Rust; các command git dùng đúng `repo` (không phải `repoPath`).
- Test (`cargo test -j 1`): `app_info_dung_version_va_app_id`, `parse_status_dung_cho_m_a_va_untracked`, `parse_status_danh_dau_xung_dot_u`, `assign_lanes_tach_hai_nhanh`, `lane_map_doc_dung_hash_va_cha`, `git_that_tren_repo_tam` (tạo repo tạm rồi chạy git thật + tag/reflog/worktree/remote + phân trang `git_log_graph`).

---

## 5. Các khối chính trong `ui/index.html`

Đánh dấu bằng comment `/* ===== SECTION: … ===== */`.

### CSS
| Section | Nội dung |
|---|---|
| `DESIGN TOKENS` | toàn bộ biến màu/kích thước/easing trong `:root`. |
| `BASE` | reset, nền chấm mờ, scrollbar, con trỏ sáng. |
| `SPLASH` | màn hình chào + vẽ nét logo. |
| `WELCOME` | màn hình chọn repo. |
| `NÚT BẤM CHUNG` | `.btn`, `.btn.primary` (viền gradient chạy), ripple. |
| `TITLEBAR` | ~~thanh tiêu đề tự vẽ~~ → `TABBAR`: thanh tab repo dưới khung cửa sổ gốc. |
| `LAYOUT` | sidebar/content/statusbar, `.nav-indicator`. |
| `CHUYỂN MÀN HÌNH + STAGGER` | `.screen`, `.stagger`. |
| `SKELETON` | `.sk-row` shimmer. |
| `MÀN THAY ĐỔI` | file list, checkbox vẽ nét, commit box, diff. |
| `MÀN LỊCH SỬ (GRAPH)` | svg path/node, HEAD ring, ripple, chip nhãn (cao bằng dòng chữ), nút chuyển trang. |
| `PANEL CHI TIẾT COMMIT` | `.detail` trượt phải. |
| `MÀN NHÁNH` | thẻ nhánh. |
| `MÀN CÔNG CỤ / CÀI ĐẶT` | `.tools-wrap`/`.tool-block`/`.tools-cards`, `.settings-form`, banner xung đột `.op-banner`. |
| `COMMAND PALETTE` | `.palette-*`. |
| `HỘP THOẠI TRONG APP` | `#askbox`/`.ask-*` — hộp thoại nhập liệu, chọn, xác nhận thay `prompt()`/`confirm()`. |
| `TOAST & TOOLTIP` | `.toast`, `.tooltip`. |
| `REDUCED MOTION` | tắt hiệu ứng nặng. |

### HTML (các khối id chính)
`#splash` · `#welcome` (`#btn-open-repo`/`#btn-clone-repo`) · `#app` (`#tabs`/`#tab-add` — khung cửa sổ do Windows vẽ, không còn nút tự vẽ) · `#askbox` (hộp thoại trong app) · `#sidebar`/`#nav`/`#nav-indicator` · `#content` với `#screen-changes` (+ `#op-banner`), `#screen-history`, `#screen-branches`, `#screen-stash`, `#screen-tools` (`#gh-release`, `#tag-list`/`#tag-new`, `#wt-list`/`#wt-new`, `#sub-list`/`#sub-add`/`#sub-update`, `#reflog-list`), `#screen-settings` (`#remote-list`/`#remote-add`, `#cfg-name`/`#cfg-email`/`#cfg-global`/`#cfg-save`, `#shortcut-create`) · `#files-list` · `#commit-msg`/`#commit-btn` · `#diff-body` · `#graph-svg`/`#commits-list` (+ nút trang `#page-prev`/`#page-info`/`#page-next`) · `#branches-grid` · `#stash-list` · `#detail` · `#palette` · `#toasts` · `#tooltip` · `#cursor-glow` · statusbar `#sb-branch`/`#sb-push`/`#sb-pull`/`#sb-sync`.

### JS (các hàm chính)
| Hàm | Việc |
|---|---|
| `invoke(cmd, args)` / `gitCall(cmd, args)` / `needApp()` | cầu nối Tauri; `gitCall` bắt lỗi → toast; `needApp` chặn ghi khi xem trước. |
| `restoreTabs()` / `renderTabs()` / `openFolder()` / `addRepo()` / `activate()` / `closeTab()` | **tab repo**: mở thư mục (dialog), nhận diện/khởi tạo repo, nhiều tab, lưu `localStorage`. |
| `loadStatus/loadLog/loadBranches/loadStashes/loadOpState/loadTags/loadWorktrees/loadSubmodules/loadReflog/loadRemotes` / `refreshAll()` | nạp dữ liệu git thật của tab đang mở rồi vẽ lại. `loadLog` nạp **một trang** 1000 commit (biến `PAGE`, `PAGE_SIZE`, `COMMIT_TOTAL`). |
| `renderChanges()` / `toggleStage()` / `showDiff()` / `updateChangesSub()` | màn Thay đổi (stage/unstage/diff thật; file xung đột có nút Giữ của tôi/họ/Đã xong). |
| `doCommit()` | commit thật (loading → commit → toast → nhảy sang sơ đồ). |
| `renderHistory(animateAll)` | dựng SVG + danh sách commit của **trang hiện tại**, hoạt hoạ vẽ dần. |
| `renderPager()` / `gotoPage(n)` | nút **‹ Trước / Sau ›** + nhãn **Trang N/M** đầu màn Lịch sử (chỉ hiện khi repo > 1000 commit). |
| `graphAncestors(id)` / `bindGraphHover()` | highlight tổ tiên khi hover commit. |
| `openDetail(id)` / `cherryPick(id)` / `resetTo(id)` | panel chi tiết commit + nút cherry-pick / đưa nhánh về commit (reset soft/mixed/hard). |
| `renderBranches()` / `branchAction()` / `newBranchDialog()` | màn Nhánh (chuyển/gộp/rebase/xoá/tạo thật). |
| `renderStashes()` / `stashPush()` / `stashAction()` | màn Stash. |
| `refreshTools()` / `renderTags/renderWorktrees/renderSubmodules/renderReflog()` / `tagNew/tagDelete/worktreeNew/worktreeRemove/submoduleAdd/submoduleUpdate/submoduleRemove` | màn Công cụ (tag, worktree, submodule, reflog). |
| `renderSettings()` / `renderRemotes/remoteAdd/remoteEdit/remoteRemove` / `loadConfig/cfgSave` / `createShortcut` | màn Cài đặt (remote, user.name/user.email local/global, tạo lối tắt Desktop). |
| `renderOpBanner()` / `opContinue()` / `opAbort()` / `resolveFile(path, side)` | banner thao tác dở (merge/rebase/cherry-pick) + xử lý xung đột. |
| `cloneDialog()` | nhân bản repo (clone) từ welcome hoặc palette. |
| `remoteAction()` / `stageAll()` / `undoLast()` / `updateStatusbar()` | push/pull/fetch, chọn tất cả, hoàn tác, thanh trạng thái. |
| `switchScreen(name)` / `withSkeleton()` / `moveIndicator()` | điều hướng + skeleton + chỉ báo. |
| `openPalette()` / `filterPalette()` / `runPalette()` | Command Palette. |
| `toast()` / `initTooltips()` / `initRipple()` / `initCursorGlow()` | phản hồi & hiệu ứng. |
| `askDialog()` / `askText()` / `askConfirm()` | hộp thoại trong app (nhập/chọn/xác nhận) thay `prompt()`/`confirm()`. |
| `githubRelease()` / `ghToken()` / `saveGhToken()` | đẩy nhánh + tag lên GitHub và tạo Release (token lưu localStorage). |

---

## 6. Design tokens (biến CSS)

| Nhóm | Biến |
|---|---|
| Nền | `--bg:#0B0B0C`, `--surface1:#111113`, `--surface2:#17171A`, `--border:#26262B` |
| Chữ | `--text:#EDEDEF`, `--text-dim:#8A8A93` |
| Nhấn | `--accent1:#FF3B30`, `--accent2:#FF7A1A`, `--accent-grad`, `--accent-hover`, `--glow:rgba(255,90,30,.35)` |
| Trạng thái diff | `--add:#3DDC97`, `--del:#FF4D4D` |
| Làn nhánh | `--lane1..--lane5` (`#FF3B30,#FF7A1A,#FFB020,#FF5C8A,#C9C9D1`) |
| Hình | `--radius`, `--radius-lg`, `--shadow` |
| Chuyển động | `--ease-out`, `--ease-back` (overshoot), `--fast/--mid/--slow` |
| Font | `--font` (Segoe UI Variable…), `--mono` (Cascadia Code…) |

---

## 7. Danh sách animation (tên class / keyframes / hàm)

| Hiệu ứng | Cách làm |
|---|---|
| Logo splash vẽ nét | `.splash-logo path` + `@keyframes draw` (stroke-dashoffset). |
| Mờ dần vào app | `#splash.out` (opacity + blur). |
| Vào lần lượt khối UI | `.stagger > *` + `@keyframes staggerIn`, delay tính trong `restartStagger()`. |
| Chuyển màn hình | `.screen` (+`.active`/`.leaving`) — opacity + translateX. |
| Sơ đồ vẽ dần | `renderHistory(true)` set `stroke-dashoffset` cho `path.link`. |
| Nút commit "bật" lên | `@keyframes nodePop` (`.node-pop`, overshoot). |
| Commit mới rơi vào | `@keyframes nodeDrop` (`.node-drop`) + `.ripple-ring`. |
| HEAD nhịp thở | `.head-ring` + `@keyframes breath`. |
| Hover commit | `.dim`/`.hl` trên `g.commit`, `path.link`, `.commit-row`. |
| Nút lún / bật lại | `.btn:active{transform:scale(.96)}`, `.btn:hover` translateY. |
| Viền gradient chạy | `.btn.primary::after` (conic + `@property --gp-angle` + `@keyframes gp-spin`). |
| Ripple điểm bấm | `.ripple` + `@keyframes ripple` (tạo trong `initRipple()`). |
| Checkbox vẽ nét | `.check svg` stroke-dashoffset khi `.file-row.staged`. |
| Hàng nhấp nháy viền cam | `.file-row.flash` + `@keyframes flashBorder`. |
| Chỉ báo sidebar trượt | `.nav-indicator` + `moveIndicator()`. |
| Icon nảy khi hover | `.nav-item:hover svg` translateY/scale. |
| Vầng sáng theo chuột | `#cursor-glow` + `initCursorGlow()` (rAF, lerp). |
| Panel chi tiết trượt | `.detail.open` translateX. |
| Palette phóng to + mờ nền | `#palette.show` scale + `.palette-backdrop` blur. |
| Skeleton shimmer | `.sk-row::after` + `@keyframes shimmer`. |
| Toast / tooltip | `.toast.in/.out`, `.tooltip.show`. |
| Tôn trọng reduced motion | block `@media (prefers-reduced-motion: reduce)`. |

---

## 8. Gắn lệnh git thật (giai đoạn 2 — đã làm)

1. **Backend:** mọi command `git_*` đã được triển khai bằng helper `git(repo, args)` dùng `std::process::Command` (không cần crate `git2`). Helper ẩn cửa sổ console (`CREATE_NO_WINDOW`), đặt `GIT_TERMINAL_PROMPT=0` để không treo UI khi cần đăng nhập, và trả lỗi là stderr của git để hiển thị thẳng.
2. **Hình dạng dữ liệu trả về** (khớp mảng mock cũ):
   - `git_status` → `[{ id, status:"M|A|D|R|?", path, staged, plus, minus }]`
   - `git_log_graph(repo, offset?, limit?)` → `{ total, commits: [{ id, lane, parents:[id], msg, author, date, branch?, tag?, head, merge }] }` — làn tính trong Rust (`lane_map` trên toàn bộ lịch sử + `assign_lanes`), `head` đánh dấu theo `rev-parse HEAD`, phân trang bằng `--skip`/`--max-count`.
   - `git_branches` → `[{ name, current, ahead, behind, tip }]`
   - `git_show_commit` → `{ hash, msg, author, date, branch?, tag?, files:[{ path, status, plus, minus }] }`
3. **UI:** các hàm `render*` giữ nguyên; `loadStatus/loadLog/loadBranches/loadStashes` đổ dữ liệu thật vào biến trạng thái rồi vẽ lại. `refreshAll()` nạp lại sau mỗi thao tác ghi.
4. **An toàn:** mọi command trả `Result<_, String>`; UI hiện toast khi lỗi. Thao tác phá huỷ (xoá nhánh, hoàn tác commit, bỏ stash, gộp/chuyển nhánh) đều hỏi xác nhận bằng `confirm()`.
5. **Mở repo thật:** `#btn-open-repo` và nút `+` mở hộp thoại chọn thư mục (`tauri-plugin-dialog`, quyền `dialog:default`). Nếu thư mục chưa phải repo → hỏi và `git init`. Mỗi repo là một tab (`REPOS`), lưu ở `localStorage`.

---

## 8b. Giai đoạn 3 — tính năng git đầy đủ (đã làm)

- **Clone:** `git_clone` + nút "Nhân bản repo (clone)…" ở màn chào và palette (chọn thư mục cha → đặt tên → clone).
- **Tag:** màn **Công cụ** cho tạo (nhẹ/chú thích) & xoá tag; tag cũng hiện trong trang trí lịch sử.
- **Worktree / Submodule / Reflog:** màn **Công cụ** với danh sách + thao tác (thêm/xoá worktree, thêm/cập nhật/xoá submodule, xem reflog và đưa nhánh về mốc bất kỳ).
- **Rebase / Cherry-pick / Reset:** nút *Rebase* trên thẻ nhánh, *Cherry-pick* và *Đưa nhánh về đây…* trong chi tiết commit (chọn soft/mixed/hard).
- **Xử lý xung đột trực quan:** backend `git_op_state` dò thao tác dở; màn Thay đổi hiện **banner** (Tiếp tục / Huỷ) và mỗi file xung đột có nút **Giữ của tôi / Giữ của họ / Đã xong**. Không để git mở editor: đặt `GIT_EDITOR=true` + `GIT_SEQUENCE_EDITOR=true`.
- **Cấu hình:** màn **Cài đặt** quản lý remote (thêm/sửa URL/xoá) và `user.name`/`user.email` (local hoặc `--global`).
- **Lối tắt Desktop & Start Menu:** nút trong Cài đặt gọi `create_desktop_shortcut` / `create_start_menu_shortcut` (PowerShell tạo `GitPulse.lnk` cùng tên với bộ cài nên không trùng; lối tắt Start Menu đặt trong `%APPDATA%\Microsoft\Windows\Start Menu\Programs` để app hiện trong danh sách ứng dụng); installer tick sẵn ô "Create a desktop shortcut".
- **Sửa lỗi giai đoạn 2:** các command Rust đặt tên tham số là `repo`, nhưng JS gọi `repoPath` → mọi lệnh git thất bại âm thầm (UI rơi về dữ liệu mẫu). Đã đồng bộ JS sang `repo`.

---

## 9. Giả định đã chọn (khi đề bài còn mơ hồ)

- **Bộ cài tiếng Anh:** máy không có `Vietnamese.isl`; dùng mặc định English, có chú thích sẵn để chuyển sang tiếng Việt nếu có file.
- **Bundler của Tauri tắt** (`bundle.active=false`) vì bộ cài do Inno Setup tạo; `build.bat` dùng thẳng `cargo build --release` (không cần `tauri-cli`, vốn rất nặng để cài). Biến `SO_JOB` (mặc định 1) giới hạn số job biên dịch để build được trên máy ít RAM.
- **Icon sinh sẵn:** bộ `src-tauri/icons/` đã được tạo và lưu trong repo (máy yếu không cài nổi `tauri-cli` để chạy `cargo tauri icon`; lệnh đó chỉ cần khi muốn đổi icon).
- **`withGlobalTauri: true`** để UI gọi API cửa sổ/`invoke` mà không cần npm/CDN (đảm bảo offline).
- **CSP** cho phép `'unsafe-inline'` cho `script`/`style` vì UI là 1 file tự chứa; vẫn chặn mọi nguồn mạng ngoài (`connect-src` chỉ `ipc`). **Quan trọng:** Tauri tự chèn `nonce` vào `style-src`/`script-src`, và theo chuẩn CSP thì có `nonce` là `'unsafe-inline'` **bị bỏ qua** → mọi inline `style` trong markup bị chặn (từng làm hàng commit mất `height:46px`, lệch sơ đồ). Đã tắt việc chèn nonce cho `style-src` bằng `dangerousDisableAssetCspModification: ["style-src"]` trong `tauri.conf.json`; **phải build lại release** vì CSP được nhúng lúc biên dịch.
- **GUID app:** `8F3C1A72-4B6E-4D9A-9C51-7E2B0A5D6F13` (cố định, dùng ở Rust + Inno).
- **Repo mở thật bằng hộp thoại chọn thư mục;** thư mục chưa phải repo thì hỏi và `git init`. Nhiều repo mở thành nhiều tab, danh sách tab lưu ở `localStorage`.
- **App gọi `git.exe` bên ngoài** (không nhúng thư viện git): máy cần cài Git và có trong PATH; nếu không, lỗi hiện thành toast.
- **Đã làm (giai đoạn 3):** clone, quản lý tag, rebase, cherry-pick, worktree, reflog, submodule, cấu hình remote/user trong Cài đặt, xử lý merge conflict trực quan, tạo lối tắt Desktop. **Đã làm (giai đoạn 4):** khung cửa sổ gốc Windows, hộp thoại trong app, đẩy lên GitHub kèm Release. **Còn lại (giai đoạn sau):** cập nhật tự động (đọc `latest.json`), palette mở rộng thêm.
- **Đẩy lên GitHub:** dùng `curl.exe` (Windows 10+ có sẵn) + GitHub REST API, không thêm crate mạng. Cần Personal Access Token (nhập trong app, lưu `localStorage`; có nút mở trang tạo token); remote phải trỏ tới GitHub (`github.com/owner/repo`).
- **Version một nguồn:** version nằm ở `VERSION`; `build.bat` đọc rồi đồng bộ sang `tauri.conf.json` + `Cargo.toml` và truyền `/DMyAppVersion` cho `installer/setup.iss`. Đổi version chỉ cần sửa `VERSION`.
- **Palette** gắn `Ctrl+K` (và có thể mở rộng thêm nút trên UI sau).
- **Phân trang & tốc độ:** màn Lịch sử nạp **1000 commit/trang** (`--skip`/`--max-count`, tổng số lấy song song bằng `rev-list --count`); chip nhãn trong danh sách commit cao bằng dòng chữ. `git_status` chạy 3 lệnh git song song và `git_log_graph` chạy 3 lệnh song song (log trang + `rev-list --count` + log nhẹ `%h %p` để tính làn toàn cục) (mở tiến trình là phần đắt nhất trên Windows, đặc biệt khi có antivirus quét mỗi tiến trình mới). Skeleton hiện **song song trong lúc nạp** (tối thiểu 120 ms), không đợi thêm sau khi dữ liệu đã về.
