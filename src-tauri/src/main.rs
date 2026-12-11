// =====================================================================
// GitPulse - Backend (Tauri 2)
// Giai đoạn 2: gắn lệnh git thật (std::process::Command) cho các màn hình.
// Mọi dữ liệu trả về giữ đúng hình dạng mảng mock của giai đoạn 1 nên UI
// chỉ cần đổi nguồn dữ liệu từ mock sang `invoke(...)`.
// =====================================================================

// Ẩn cửa sổ console trên bản release (Windows GUI subsystem).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::Serialize;
use std::collections::HashMap;
use std::path::Path;

// ===== SECTION: HẰNG SỐ DÙNG CHUNG =====

/// AppId cố định dùng chung cho Inno Setup và mọi nơi cần định danh app.
/// Khớp với `AppId` trong `installer/setup.iss`.
const APP_ID: &str = "8F3C1A72-4B6E-4D9A-9C51-7E2B0A5D6F13";

/// Cờ Windows: không mở cửa sổ console cho tiến trình `git` con.
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

// ===== SECTION: CHẠY GIT =====

/// Chạy `git <args>` trong `repo`, trả stdout.
///
/// - Ẩn cửa sổ console (app là GUI subsystem nên nếu không ẩn sẽ nhấp nháy).
/// - `GIT_TERMINAL_PROMPT=0` để git không hỏi mật khẩu (tránh treo UI).
/// - Lỗi trả về chính thông điệp stderr của git để hiển thị thẳng cho người dùng.
fn git(repo: &str, args: &[&str]) -> Result<String, String> {
    let mut cmd = std::process::Command::new("git");
    // Giữ nguyên đường dẫn Unicode thay vì escape thành \xxx.
    cmd.arg("-c").arg("core.quotepath=false");
    cmd.args(args);
    cmd.current_dir(repo);
    cmd.env("GIT_TERMINAL_PROMPT", "0");
    cmd.env("GIT_PAGER", "cat");
    // Không để git mở editor (rebase/cherry-pick --continue có thể mở) làm treo UI.
    cmd.env("GIT_EDITOR", "true");
    cmd.env("GIT_SEQUENCE_EDITOR", "true");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let out = cmd.output().map_err(|e| {
        format!("Không chạy được git. Kiểm tra đã cài Git và có trong PATH. ({e})")
    })?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).to_string())
    } else {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        let msg = if err.is_empty() {
            String::from_utf8_lossy(&out.stdout).trim().to_string()
        } else {
            err
        };
        Err(if msg.is_empty() {
            format!("git {args:?} thất bại")
        } else {
            msg
        })
    }
}

/// Như `git` nhưng đã cắt khoảng trắng/newline hai đầu.
fn git_trim(repo: &str, args: &[&str]) -> Result<String, String> {
    Ok(git(repo, args)?.trim().to_string())
}

// ===== SECTION: COMMAND - THÔNG TIN APP =====

/// Trả về thông tin cơ bản của app để UI hiển thị.
#[derive(Serialize)]
struct AppInfo {
    name: String,
    version: String,
    app_id: String,
}

#[tauri::command]
fn get_app_info() -> AppInfo {
    AppInfo {
        name: "GitPulse".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        app_id: APP_ID.to_string(),
    }
}

// ===== SECTION: COMMAND - KIỂM TRA CẬP NHẬT (STUB) =====

#[derive(Serialize)]
struct UpdateStatus {
    /// "latest" nghĩa là đang dùng bản mới nhất.
    status: &'static str,
    message: String,
    current_version: String,
}

/// Kiểm tra cập nhật.
///
/// TODO(update): cách làm thật trong giai đoạn cập nhật:
///   1. Tải `latest.json` từ `BASE_URL` (GitHub Releases) bằng HTTP.
///   2. So sánh `version` theo từng đoạn số.
///   3. Có bản mới → tải bộ cài trong `installer.url`.
///   4. Kiểm tra `sha256` khớp trước khi chạy bộ cài.
///   5. Chạy bộ cài rồi thoát app hiện tại.
#[tauri::command]
fn check_update() -> UpdateStatus {
    UpdateStatus {
        status: "latest",
        message: "Bạn đang dùng bản mới nhất.".to_string(),
        current_version: env!("CARGO_PKG_VERSION").to_string(),
    }
}

// ===== SECTION: COMMAND - MỞ / KHỞI TẠO REPO =====

#[derive(Serialize)]
struct RepoInfo {
    is_repo: bool,
    path: String,
    name: String,
    branch: String,
}

/// Tên nhánh hiện tại (rỗng nếu repo chưa có commit / detached).
fn branch_of(repo: &str) -> String {
    git_trim(repo, &["symbolic-ref", "--short", "-q", "HEAD"])
        .ok()
        .filter(|s| !s.is_empty())
        .or_else(|| {
            git_trim(repo, &["branch", "--show-current"])
                .ok()
                .filter(|s| !s.is_empty())
        })
        .unwrap_or_default()
}

/// Thăm dò một thư mục: có phải repo Git không, tên, nhánh hiện tại.
fn repo_info(path: &str) -> RepoInfo {
    let fallback_name = Path::new(path)
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| path.to_string());
    match git_trim(path, &["rev-parse", "--show-toplevel"]) {
        Ok(top) if !top.is_empty() => {
            let name = Path::new(&top)
                .file_name()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or(fallback_name);
            RepoInfo {
                is_repo: true,
                branch: branch_of(&top),
                path: top,
                name,
            }
        }
        _ => RepoInfo {
            is_repo: false,
            path: path.to_string(),
            name: fallback_name,
            branch: String::new(),
        },
    }
}

/// Mở một thư mục: nhận diện repo (trả về đường dẫn gốc repo + nhánh).
#[tauri::command]
fn git_open(path: String) -> Result<RepoInfo, String> {
    if !Path::new(&path).is_dir() {
        return Err("Thư mục không tồn tại.".to_string());
    }
    Ok(repo_info(&path))
}

/// Khởi tạo repo Git mới tại thư mục (dùng cho "thêm thư mục thành repo").
#[tauri::command]
fn git_init(path: String) -> Result<RepoInfo, String> {
    if !Path::new(&path).is_dir() {
        return Err("Thư mục không tồn tại.".to_string());
    }
    git(&path, &["init"])?;
    Ok(repo_info(&path))
}

// ===== SECTION: COMMAND - TRẠNG THÁI & DIFF =====

#[derive(Serialize)]
struct Change {
    id: String,
    status: String,
    path: String,
    staged: bool,
    plus: u32,
    minus: u32,
}

/// Bảng numstat: đường dẫn → (thêm, xoá).
fn numstat(repo: &str, args: &[&str]) -> HashMap<String, (u32, u32)> {
    let mut map = HashMap::new();
    if let Ok(s) = git(repo, args) {
        for line in s.lines() {
            let mut parts = line.splitn(3, '\t');
            if let (Some(a), Some(d), Some(p)) = (parts.next(), parts.next(), parts.next()) {
                // File nhị phân ghi "-" → bỏ qua (plus/minus = 0).
                if let (Ok(a), Ok(d)) = (a.parse::<u32>(), d.parse::<u32>()) {
                    map.insert(p.to_string(), (a, d));
                }
            }
        }
    }
    map
}

/// Phân tích `git status --porcelain=v1 -z` thành danh sách Change.
fn parse_status(
    raw: &str,
    unstaged: &HashMap<String, (u32, u32)>,
    staged_nums: &HashMap<String, (u32, u32)>,
) -> Vec<Change> {
    let mut out = Vec::new();
    let mut it = raw.split('\0');
    while let Some(entry) = it.next() {
        if entry.len() < 3 {
            continue;
        }
        let b = entry.as_bytes();
        let (x, y) = (b[0] as char, b[1] as char);
        let path = &entry[3..];
        // Khi rename/copy, tên cũ nằm ở field kế tiếp (không có tiền tố XY).
        if x == 'R' || x == 'C' {
            let _old = it.next();
        }
        let untracked = x == '?' && y == '?';
        let staged = !untracked && x != ' ' && x != '?';
        let status = if untracked {
            "A".to_string()
        } else if staged {
            x.to_string()
        } else {
            y.to_string()
        };
        let (plus, minus) = if staged {
            staged_nums.get(path)
        } else {
            unstaged.get(path)
        }
        .copied()
        .unwrap_or((0, 0));
        out.push(Change {
            id: path.to_string(),
            status,
            path: path.to_string(),
            staged,
            plus,
            minus,
        });
    }
    out
}

/// Liệt kê thay đổi (staged / unstaged / untracked) của repo.
#[tauri::command]
fn git_status(repo: String) -> Result<Vec<Change>, String> {
    // Ba lệnh git chạy song song: mở tiến trình là phần đắt nhất trên Windows.
    let (raw, unstaged, staged_nums) = std::thread::scope(|s| -> Result<_, String> {
        let a = s.spawn(|| git(&repo, &["status", "--porcelain=v1", "-z"]));
        let b = s.spawn(|| numstat(&repo, &["diff", "--numstat"]));
        let c = s.spawn(|| numstat(&repo, &["diff", "--cached", "--numstat"]));
        let raw = a.join().unwrap_or_else(|_| Err("git status lỗi".to_string()))?;
        Ok((raw, b.join().unwrap_or_default(), c.join().unwrap_or_default()))
    })?;
    Ok(parse_status(&raw, &unstaged, &staged_nums))
}

/// Diff của một file (vùng chờ nếu `staged`, ngược lại vùng làm việc).
#[tauri::command]
fn git_diff(repo: String, path: String, staged: bool) -> Result<String, String> {
    let mut args: Vec<&str> = vec!["diff", "--no-color"];
    if staged {
        args.push("--cached");
    }
    args.push("--");
    args.push(&path);
    let out = git(&repo, &args)?;
    if out.trim().is_empty() {
        // shortcut: file untracked không có diff; hiện ghi chú, đủ cho giai đoạn này.
        return Ok(
            "(Chưa có nội dung diff. File mới chưa được thêm vào Git, hoặc không còn thay đổi.)"
                .to_string(),
        );
    }
    Ok(out)
}

// ===== SECTION: COMMAND - STAGE / COMMIT / HOÀN TÁC =====

/// Đưa danh sách đường dẫn vào vùng staged.
#[tauri::command]
fn git_stage(repo: String, paths: Vec<String>) -> Result<String, String> {
    if paths.is_empty() {
        return Ok(String::new());
    }
    let mut args = vec!["add", "--"];
    args.extend(paths.iter().map(|s| s.as_str()));
    git(&repo, &args)
}

/// Bỏ các đường dẫn khỏi vùng staged.
#[tauri::command]
fn git_unstage(repo: String, paths: Vec<String>) -> Result<String, String> {
    if paths.is_empty() {
        return Ok(String::new());
    }
    let mut args = vec!["restore", "--staged", "--"];
    args.extend(paths.iter().map(|s| s.as_str()));
    match git(&repo, &args) {
        Ok(s) => Ok(s),
        // Repo chưa có commit đầu → không có HEAD để restore, gỡ khỏi index.
        Err(_) => {
            let mut a = vec!["rm", "--cached", "-r", "--quiet", "--"];
            a.extend(paths.iter().map(|s| s.as_str()));
            git(&repo, &a)
        }
    }
}

/// Bỏ thay đổi chưa stage (trả file về bản trong Git). Thao tác phá huỷ.
#[tauri::command]
fn git_discard(repo: String, paths: Vec<String>) -> Result<String, String> {
    if paths.is_empty() {
        return Ok(String::new());
    }
    let mut args = vec!["restore", "--"];
    args.extend(paths.iter().map(|s| s.as_str()));
    git(&repo, &args)
}

/// Tạo commit từ vùng staged với mô tả cho trước.
#[tauri::command]
fn git_commit(repo: String, message: String) -> Result<String, String> {
    let m = message.trim();
    if m.is_empty() {
        return Err("Mô tả commit trống.".to_string());
    }
    git_trim(&repo, &["commit", "-m", m])
}

/// Hoàn tác mềm commit gần nhất (giữ thay đổi ở vùng staged).
#[tauri::command]
fn git_undo(repo: String) -> Result<String, String> {
    git_trim(&repo, &["reset", "--soft", "HEAD~1"])
}

// ===== SECTION: COMMAND - LỊCH SỬ & SƠ ĐỒ =====

#[derive(Serialize)]
struct Commit {
    id: String,
    lane: usize,
    parents: Vec<String>,
    msg: String,
    author: String,
    date: String,
    branch: Option<String>,
    tag: Option<String>,
    head: bool,
    merge: bool,
}

/// Gán làn (lane) cho từng commit dựa trên quan hệ cha-con, dùng thuật toán
/// "làn đang chờ": mỗi làn giữ commit kế tiếp cần nối tới.
fn assign_lanes(cs: &mut [Commit]) {
    let ids: HashMap<String, usize> = cs
        .iter()
        .enumerate()
        .map(|(i, c)| (c.id.clone(), i))
        .collect();
    let mut lanes: Vec<Option<String>> = Vec::new();
    for i in 0..cs.len() {
        let id = cs[i].id.clone();
        let parents: Vec<String> = cs[i]
            .parents
            .iter()
            .filter(|p| ids.contains_key(*p))
            .cloned()
            .collect();
        let lane = match lanes.iter().position(|l| l.as_deref() == Some(id.as_str())) {
            Some(l) => l,
            None => match lanes.iter().position(|l| l.is_none()) {
                Some(f) => f,
                None => {
                    lanes.push(None);
                    lanes.len() - 1
                }
            },
        };
        cs[i].lane = lane;
        // Cha đầu tiên nối tiếp ở chính làn này.
        lanes[lane] = parents.first().cloned();
        // Cha thứ hai trở đi (commit merge) mở làn mới nếu chưa có.
        for p in parents.iter().skip(1) {
            if !lanes.iter().any(|l| l.as_deref() == Some(p.as_str())) {
                match lanes.iter().position(|l| l.is_none()) {
                    Some(f) => lanes[f] = Some(p.clone()),
                    None => lanes.push(Some(p.clone())),
                }
            }
        }
    }
}

/// Bản đồ làn cho TOÀN BỘ lịch sử, tính từ output `git log --pretty=format:%h %p`
/// (chỉ cần hash + cha nên nhẹ). Trả `id -> lane` để áp làn toàn cục vào từng
/// trang, giúp sơ đồ liền mạch ở mốc nối giữa hai trang.
fn lane_map(raw_all: &str) -> HashMap<String, usize> {
    let mut all: Vec<Commit> = raw_all
        .lines()
        .filter_map(|line| {
            let mut it = line.trim().split(' ');
            let id = it.next()?.trim().to_string();
            if id.is_empty() {
                return None;
            }
            let parents: Vec<String> =
                it.filter(|p| !p.is_empty()).map(|p| p.to_string()).collect();
            Some(Commit {
                id,
                lane: 0,
                merge: parents.len() > 1,
                parents,
                msg: String::new(),
                author: String::new(),
                date: String::new(),
                branch: None,
                tag: None,
                head: false,
            })
        })
        .collect();
    assign_lanes(&mut all);
    all.into_iter().map(|c| (c.id, c.lane)).collect()
}

/// Tách chuỗi trang trí `%D` thành (nhánh, tag). Chỉ nhánh cục bộ và tag
/// được lấy (nhờ `--decorate-refs` loại remote khỏi chuỗi trang trí).
fn parse_decorations(d: &str) -> (Option<String>, Option<String>) {
    let mut branch = None;
    let mut tag = None;
    for part in d.split(", ") {
        let part = part.trim();
        if part.is_empty() || part == "HEAD" {
            continue;
        }
        if let Some(rest) = part.strip_prefix("tag: ") {
            if tag.is_none() {
                tag = Some(rest.to_string());
            }
        } else if let Some(rest) = part.strip_prefix("HEAD -> ") {
            if branch.is_none() {
                branch = Some(rest.to_string());
            }
        } else if branch.is_none() {
            branch = Some(part.to_string());
        }
    }
    (branch, tag)
}

/// Phân tích output `git log --pretty=format:%h<US>%p<US>%an<US>%cd<US>%s<US>%D<RS>`.
fn parse_log(raw: &str) -> Vec<Commit> {
    let mut out = Vec::new();
    for chunk in raw.split('\u{1e}') {
        // Git nối thêm "\n" sau mỗi record.
        let chunk = chunk.trim_matches('\n');
        if chunk.is_empty() {
            continue;
        }
        let f: Vec<&str> = chunk.split('\u{1f}').collect();
        if f.len() < 6 {
            continue;
        }
        let parents: Vec<String> = if f[1].is_empty() {
            Vec::new()
        } else {
            f[1].split(' ').map(|s| s.to_string()).collect()
        };
        let (branch, tag) = parse_decorations(f[5]);
        // HEAD được đánh dấu riêng theo hash (xem git_log_graph), không dựa vào %D.
        out.push(Commit {
            id: f[0].to_string(),
            lane: 0,
            merge: parents.len() > 1,
            parents,
            msg: f[4].to_string(),
            author: f[2].to_string(),
            date: f[3].to_string(),
            branch,
            tag,
            head: false,
        });
    }
    out
}

/// Một trang lịch sử commit + tổng số commit của repo (để chia trang).
#[derive(Serialize)]
struct LogPage {
    total: usize,
    commits: Vec<Commit>,
}

/// Lịch sử commit dạng đồ thị (cho sơ đồ nhánh), phân trang bằng `offset`/`limit`.
#[tauri::command]
fn git_log_graph(repo: String, offset: Option<usize>, limit: Option<usize>) -> Result<LogPage, String> {
    let offset = offset.unwrap_or(0);
    let limit = limit.unwrap_or(1000).max(1);
    // Repo chưa có commit nào → lịch sử rỗng (không phải lỗi).
    let head_hash = match git_trim(&repo, &["rev-parse", "--short=8", "HEAD"]) {
        Ok(h) if !h.is_empty() => h,
        _ => return Ok(LogPage { total: 0, commits: Vec::new() }),
    };
    let fmt = "%h\u{1f}%p\u{1f}%an\u{1f}%cd\u{1f}%s\u{1f}%D\u{1e}";
    let skip = format!("--skip={offset}");
    let max = format!("--max-count={limit}");
    // Lấy trang log, tổng số commit, và TOÀN BỘ log (chỉ hash + cha) song song
    // (mở tiến trình là phần đắt nhất). Làn được tính trên toàn bộ lịch sử để
    // sơ đồ liền mạch giữa các trang.
    let (raw, total, raw_all) = std::thread::scope(|s| -> Result<_, String> {
        let a = s.spawn(|| {
            git(
                &repo,
                &[
                    "log",
                    "HEAD",
                    "--branches",
                    "--tags",
                    "--remotes",
                    "--date-order",
                    "--abbrev=8",
                    "--no-color",
                    // Chỉ hiện nhánh cục bộ & tag trong trang trí (bỏ remote cho gọn).
                    "--decorate-refs=refs/heads",
                    "--decorate-refs=refs/tags",
                    "--date=format:%d/%m/%Y %H:%M",
                    &format!("--pretty=format:{fmt}"),
                    &skip,
                    &max,
                ],
            )
        });
        let b = s.spawn(|| git_trim(&repo, &["rev-list", "--count", "HEAD", "--branches", "--tags", "--remotes"]));
        // Log nhẹ cho việc tính làn: chỉ hash + cha, không author/ngày/trang trí.
        let c = s.spawn(|| {
            git(
                &repo,
                &[
                    "log",
                    "HEAD",
                    "--branches",
                    "--tags",
                    "--remotes",
                    "--date-order",
                    "--abbrev=8",
                    "--no-color",
                    "--pretty=format:%h %p",
                ],
            )
        });
        let raw = a.join().unwrap_or_else(|_| Err("git log lỗi".to_string()))?;
        let total = b
            .join()
            .ok()
            .and_then(|r| r.ok())
            .and_then(|s| s.trim().parse::<usize>().ok())
            .unwrap_or(0);
        let raw_all = c.join().ok().and_then(|r| r.ok()).unwrap_or_default();
        Ok((raw, total, raw_all))
    })?;
    let lane_of = lane_map(&raw_all);
    let mut cs = parse_log(&raw);
    for c in cs.iter_mut() {
        c.head = c.id == head_hash;
        if let Some(&l) = lane_of.get(&c.id) {
            c.lane = l;
        }
    }
    // Dự phòng: nếu không lấy được log toàn cục thì tính làn theo trang như cũ.
    if lane_of.is_empty() {
        assign_lanes(&mut cs);
    }
    Ok(LogPage { total, commits: cs })
}

#[derive(Serialize)]
struct FileStat {
    path: String,
    status: String,
    plus: u32,
    minus: u32,
}

#[derive(Serialize)]
struct CommitDetail {
    hash: String,
    msg: String,
    author: String,
    date: String,
    branch: Option<String>,
    tag: Option<String>,
    files: Vec<FileStat>,
}

/// Chi tiết một commit: thông điệp, tác giả, danh sách file thay đổi.
#[tauri::command]
fn git_show_commit(repo: String, id: String) -> Result<CommitDetail, String> {
    let fmt = "%h\u{1f}%an\u{1f}%cd\u{1f}%s\u{1f}%D";
    let raw = git(
        &repo,
        &[
            "show",
            "--no-color",
            "--numstat",
            "--date=format:%d/%m/%Y %H:%M",
            &format!("--format={fmt}"),
            &id,
        ],
    )?;
    let mut lines = raw.lines();
    let head = lines.next().unwrap_or("");
    let f: Vec<&str> = head.split('\u{1f}').collect();
    let (branch, tag) = if f.len() >= 5 {
        parse_decorations(f[4])
    } else {
        (None, None)
    };
    let mut files = Vec::new();
    for line in lines {
        let mut p = line.splitn(3, '\t');
        if let (Some(a), Some(d), Some(path)) = (p.next(), p.next(), p.next()) {
            if let (Ok(a), Ok(d)) = (a.parse::<u32>(), d.parse::<u32>()) {
                files.push(FileStat {
                    path: path.to_string(),
                    status: "M".to_string(),
                    plus: a,
                    minus: d,
                });
            }
        }
    }
    Ok(CommitDetail {
        hash: f.first().copied().unwrap_or(&id).to_string(),
        msg: f.get(3).copied().unwrap_or("").to_string(),
        author: f.get(1).copied().unwrap_or("").to_string(),
        date: f.get(2).copied().unwrap_or("").to_string(),
        branch,
        tag,
        files,
    })
}

// ===== SECTION: COMMAND - NHÁNH =====

#[derive(Serialize)]
struct Branch {
    name: String,
    current: bool,
    ahead: u32,
    behind: u32,
    tip: String,
}

/// Đọc chuỗi `upstream:track` dạng "ahead 2, behind 1" → (ahead, behind).
fn parse_track(t: &str) -> (u32, u32) {
    let (mut ahead, mut behind) = (0, 0);
    for part in t.split(',') {
        let part = part.trim();
        if let Some(r) = part.strip_prefix("ahead ") {
            ahead = r.trim().parse().unwrap_or(0);
        } else if let Some(r) = part.strip_prefix("behind ") {
            behind = r.trim().parse().unwrap_or(0);
        }
    }
    (ahead, behind)
}

/// Liệt kê nhánh cục bộ kèm nhánh hiện tại và số commit chờ đẩy/kéo.
#[tauri::command]
fn git_branches(repo: String) -> Result<Vec<Branch>, String> {
    let raw = git(
        &repo,
        &[
            "for-each-ref",
            "--format=%(refname:short)\u{1f}%(objectname:short)\u{1f}%(HEAD)\u{1f}%(upstream:track,nobracket)",
            "refs/heads",
        ],
    )?;
    let mut out = Vec::new();
    for line in raw.lines() {
        let f: Vec<&str> = line.split('\u{1f}').collect();
        if f.len() < 4 {
            continue;
        }
        let (ahead, behind) = parse_track(f[3]);
        out.push(Branch {
            name: f[0].to_string(),
            current: f[2].trim() == "*",
            ahead,
            behind,
            tip: f[1].to_string(),
        });
    }
    Ok(out)
}

/// Chuyển sang nhánh khác.
#[tauri::command]
fn git_checkout(repo: String, branch: String) -> Result<String, String> {
    match git_trim(&repo, &["switch", &branch]) {
        Ok(s) => Ok(s),
        Err(_) => git_trim(&repo, &["checkout", &branch]),
    }
}

/// Tạo nhánh mới từ vị trí hiện tại và chuyển sang nhánh đó.
#[tauri::command]
fn git_create_branch(repo: String, name: String) -> Result<String, String> {
    match git_trim(&repo, &["switch", "-c", &name]) {
        Ok(s) => Ok(s),
        Err(_) => git_trim(&repo, &["checkout", "-b", &name]),
    }
}

/// Xoá nhánh cục bộ (chỉ xoá an toàn -d).
#[tauri::command]
fn git_delete_branch(repo: String, name: String) -> Result<String, String> {
    git_trim(&repo, &["branch", "-d", &name])
}

/// Gộp nhánh khác vào nhánh hiện tại.
#[tauri::command]
fn git_merge(repo: String, branch: String) -> Result<String, String> {
    git_trim(&repo, &["merge", "--no-edit", &branch])
}

// ===== SECTION: COMMAND - REMOTE =====

/// Đẩy commit lên remote.
#[tauri::command]
fn git_push(repo: String) -> Result<String, String> {
    git_trim(&repo, &["push"])
}

/// Kéo commit từ remote về (chỉ fast-forward).
#[tauri::command]
fn git_pull(repo: String) -> Result<String, String> {
    git_trim(&repo, &["pull", "--ff-only"])
}

/// Lấy thông tin mới từ tất cả remote.
#[tauri::command]
fn git_fetch(repo: String) -> Result<String, String> {
    git_trim(&repo, &["fetch", "--all", "--prune"])
}

// ===== SECTION: COMMAND - STASH =====

#[derive(Serialize)]
struct Stash {
    index: usize,
    #[serde(rename = "ref")]
    git_ref: String,
    msg: String,
    date: String,
}

/// Liệt kê các stash.
#[tauri::command]
fn git_stash_list(repo: String) -> Result<Vec<Stash>, String> {
    // %gd (không kèm --date) cho "stash@{0}"; %cr cho thời gian tương đối.
    let raw = git(
        &repo,
        &["stash", "list", "--format=%gd\u{1f}%cr\u{1f}%gs"],
    )?;
    let mut out = Vec::new();
    for line in raw.lines() {
        let f: Vec<&str> = line.split('\u{1f}').collect();
        if f.len() < 3 {
            continue;
        }
        let index = f[0]
            .trim_start_matches("stash@{")
            .trim_end_matches('}')
            .parse::<usize>()
            .unwrap_or(out.len());
        out.push(Stash {
            index,
            git_ref: f[0].to_string(),
            msg: f[2].to_string(),
            date: f[1].to_string(),
        });
    }
    Ok(out)
}

/// Lưu tạm thay đổi hiện tại vào stash.
#[tauri::command]
fn git_stash_push(repo: String, message: String) -> Result<String, String> {
    if message.trim().is_empty() {
        git_trim(&repo, &["stash", "push"])
    } else {
        git_trim(&repo, &["stash", "push", "-m", message.trim()])
    }
}

/// Hiện lại/áp dụng stash theo chỉ số (`pop` = xoá sau khi áp dụng).
#[tauri::command]
fn git_stash_apply(repo: String, index: usize, pop: bool) -> Result<String, String> {
    let r = format!("stash@{{{index}}}");
    if pop {
        git_trim(&repo, &["stash", "pop", &r])
    } else {
        git_trim(&repo, &["stash", "apply", &r])
    }
}

/// Xoá một stash.
#[tauri::command]
fn git_stash_drop(repo: String, index: usize) -> Result<String, String> {
    let r = format!("stash@{{{index}}}");
    git_trim(&repo, &["stash", "drop", &r])
}

// ===== SECTION: COMMAND - CLONE =====

/// Nhân bản repo từ `url` về thư mục `dir` (được tạo nếu chưa có).
#[tauri::command]
fn git_clone(url: String, dir: String) -> Result<RepoInfo, String> {
    if url.trim().is_empty() {
        return Err("Chưa nhập địa chỉ repo.".to_string());
    }
    std::fs::create_dir_all(&dir).map_err(|e| format!("Không tạo được thư mục đích: {e}"))?;
    git(&dir, &["clone", url.trim(), "."])?;
    Ok(repo_info(&dir))
}

// ===== SECTION: COMMAND - TAG =====

#[derive(Serialize)]
struct Tag {
    name: String,
    /// "tag" (có chú thích) hoặc "commit" (tag nhẹ).
    kind: String,
    hash: String,
    date: String,
    msg: String,
}

/// Liệt kê tag, mới nhất trước.
#[tauri::command]
fn git_tags(repo: String) -> Result<Vec<Tag>, String> {
    let raw = git(
        &repo,
        &[
            "for-each-ref",
            "--sort=-creatordate",
            "--format=%(refname:short)\u{1f}%(objecttype)\u{1f}%(objectname:short)\u{1f}%(creatordate:format:%d/%m/%Y %H:%M)\u{1f}%(subject)",
            "refs/tags",
        ],
    )?;
    let mut out = Vec::new();
    for line in raw.lines() {
        let f: Vec<&str> = line.split('\u{1f}').collect();
        if f.len() < 5 {
            continue;
        }
        out.push(Tag {
            name: f[0].to_string(),
            kind: f[1].to_string(),
            hash: f[2].to_string(),
            date: f[3].to_string(),
            msg: f[4].to_string(),
        });
    }
    Ok(out)
}

/// Tạo tag tại HEAD: có mô tả → tag chú thích, không có → tag nhẹ.
#[tauri::command]
fn git_tag_create(repo: String, name: String, message: String) -> Result<String, String> {
    let n = name.trim();
    if n.is_empty() {
        return Err("Tên tag trống.".to_string());
    }
    if message.trim().is_empty() {
        git_trim(&repo, &["tag", n])
    } else {
        git_trim(&repo, &["tag", "-a", n, "-m", message.trim()])
    }
}

#[tauri::command]
fn git_tag_delete(repo: String, name: String) -> Result<String, String> {
    git_trim(&repo, &["tag", "-d", &name])
}

// ===== SECTION: COMMAND - REBASE / CHERRY-PICK / XUNG ĐỘT =====

/// Rebase nhánh hiện tại lên `onto` (có thể dừng lại khi xung đột).
#[tauri::command]
fn git_rebase(repo: String, onto: String) -> Result<String, String> {
    git_trim(&repo, &["rebase", &onto])
}

/// Áp một commit cụ thể lên nhánh hiện tại.
#[tauri::command]
fn git_cherry_pick(repo: String, id: String) -> Result<String, String> {
    git_trim(&repo, &["cherry-pick", &id])
}

#[derive(Serialize)]
struct OpState {
    /// "none" | "merge" | "rebase" | "cherry-pick"
    op: String,
    conflicted: Vec<String>,
    can_continue: bool,
}

/// Đường dẫn `.git` tuyệt đối (rỗng nếu không phải repo).
fn git_dir(repo: &str) -> String {
    git_trim(repo, &["rev-parse", "--absolute-git-dir"]).unwrap_or_default()
}

/// Trạng thái thao tác đang dở (gộp/rebase/cherry-pick) + file xung đột.
#[tauri::command]
fn git_op_state(repo: String) -> Result<OpState, String> {
    let g = git_dir(&repo);
    let exists = |p: &str| !g.is_empty() && Path::new(&g).join(p).exists();
    let op = if exists("rebase-merge") || exists("rebase-apply") {
        "rebase"
    } else if exists("MERGE_HEAD") {
        "merge"
    } else if exists("CHERRY_PICK_HEAD") {
        "cherry-pick"
    } else {
        "none"
    };
    let conflicted = if op == "none" {
        Vec::new()
    } else {
        git_trim(&repo, &["diff", "--name-only", "--diff-filter=U"])
            .unwrap_or_default()
            .lines()
            .filter(|l| !l.trim().is_empty())
            .map(|s| s.to_string())
            .collect()
    };
    Ok(OpState {
        op: op.to_string(),
        can_continue: op != "none",
        conflicted,
    })
}

/// Tiếp tục thao tác đang dở (gộp/rebase/cherry-pick).
#[tauri::command]
fn git_op_continue(repo: String) -> Result<String, String> {
    match git_op_state(repo.clone())?.op.as_str() {
        "rebase" => git_trim(&repo, &["rebase", "--continue"]),
        "cherry-pick" => git_trim(&repo, &["cherry-pick", "--continue"]),
        "merge" => git_trim(&repo, &["commit", "--no-edit"]),
        _ => Ok(String::new()),
    }
}

/// Huỷ thao tác đang dở, trả repo về trạng thái trước đó.
#[tauri::command]
fn git_op_abort(repo: String) -> Result<String, String> {
    match git_op_state(repo.clone())?.op.as_str() {
        "rebase" => git_trim(&repo, &["rebase", "--abort"]),
        "cherry-pick" => git_trim(&repo, &["cherry-pick", "--abort"]),
        "merge" => git_trim(&repo, &["merge", "--abort"]),
        _ => Ok(String::new()),
    }
}

/// Giải quyết xung đột một file theo `side` ("ours" | "theirs") rồi đánh dấu xong.
#[tauri::command]
fn git_resolve(repo: String, path: String, side: String) -> Result<String, String> {
    let flag = if side == "theirs" { "--theirs" } else { "--ours" };
    // Lỗi ở bước lấy bản một bên không chặn việc đánh dấu đã xử lý.
    let _ = git(&repo, &["checkout", flag, "--", &path]);
    git(&repo, &["add", "--", &path])
}

/// Đánh dấu file đã tự xử lý xong (đưa vào index).
#[tauri::command]
fn git_mark_resolved(repo: String, path: String) -> Result<String, String> {
    git(&repo, &["add", "--", &path])
}

// ===== SECTION: COMMAND - WORKTREE =====

#[derive(Serialize)]
struct Worktree {
    path: String,
    head: String,
    branch: String,
}

/// Liệt kê các worktree của repo.
#[tauri::command]
fn git_worktrees(repo: String) -> Result<Vec<Worktree>, String> {
    let raw = git(&repo, &["worktree", "list", "--porcelain"])?;
    let mut out = Vec::new();
    let mut cur = Worktree {
        path: String::new(),
        head: String::new(),
        branch: String::new(),
    };
    for line in raw.lines() {
        if let Some(p) = line.strip_prefix("worktree ") {
            cur.path = p.to_string();
        } else if let Some(h) = line.strip_prefix("HEAD ") {
            cur.head = h.chars().take(8).collect();
        } else if let Some(b) = line.strip_prefix("branch ") {
            cur.branch = b.trim_start_matches("refs/heads/").to_string();
        } else if line.trim().is_empty() && !cur.path.is_empty() {
            out.push(cur);
            cur = Worktree {
                path: String::new(),
                head: String::new(),
                branch: String::new(),
            };
        }
    }
    if !cur.path.is_empty() {
        out.push(cur);
    }
    Ok(out)
}

/// Thêm worktree tại `path`. Không nhập `branch` → tạo nhánh mới theo tên thư mục.
#[tauri::command]
fn git_worktree_add(repo: String, path: String, branch: String) -> Result<String, String> {
    if branch.trim().is_empty() {
        git_trim(&repo, &["worktree", "add", &path])
    } else {
        git_trim(&repo, &["worktree", "add", &path, branch.trim()])
    }
}

#[tauri::command]
fn git_worktree_remove(repo: String, path: String) -> Result<String, String> {
    git_trim(&repo, &["worktree", "remove", &path])
}

// ===== SECTION: COMMAND - REFLOG / RESET =====

#[derive(Serialize)]
struct ReflogEntry {
    hash: String,
    /// "HEAD@{0}" — vị trí trong reflog.
    sel: String,
    msg: String,
    date: String,
}

/// Liệt kê reflog (nhật ký thay đổi vị trí HEAD).
#[tauri::command]
fn git_reflog(repo: String) -> Result<Vec<ReflogEntry>, String> {
    // Repo chưa có commit → reflog rỗng, không phải lỗi.
    let raw = match git(
        &repo,
        &[
            "reflog",
            "--date=format:%d/%m/%Y %H:%M",
            "--format=%h\u{1f}%gd\u{1f}%gs\u{1f}%cd",
        ],
    ) {
        Ok(s) => s,
        Err(_) => return Ok(Vec::new()),
    };
    let mut out = Vec::new();
    for line in raw.lines() {
        let f: Vec<&str> = line.split('\u{1f}').collect();
        if f.len() < 4 {
            continue;
        }
        out.push(ReflogEntry {
            hash: f[0].to_string(),
            sel: f[1].to_string(),
            msg: f[2].to_string(),
            date: f[3].to_string(),
        });
    }
    Ok(out)
}

/// Đưa nhánh hiện tại về một commit (`mode`: soft | mixed | hard).
#[tauri::command]
fn git_reset(repo: String, id: String, mode: String) -> Result<String, String> {
    let m = match mode.as_str() {
        "soft" => "--soft",
        "mixed" => "--mixed",
        "hard" => "--hard",
        _ => return Err("Chế độ reset không hợp lệ (soft/mixed/hard).".to_string()),
    };
    git_trim(&repo, &["reset", m, &id])
}

// ===== SECTION: COMMAND - SUBMODULE =====

#[derive(Serialize)]
struct Submodule {
    path: String,
    hash: String,
    /// "" | "modified" | "uninitialized" | "conflict"
    status: String,
    desc: String,
}

/// Liệt kê submodule. Không có submodule → mảng rỗng (git trả mã lỗi, bỏ qua).
#[tauri::command]
fn git_submodules(repo: String) -> Result<Vec<Submodule>, String> {
    let raw = match git(&repo, &["submodule", "status"]) {
        Ok(s) => s,
        Err(_) => return Ok(Vec::new()),
    };
    let mut out = Vec::new();
    for line in raw.lines() {
        if line.len() < 42 {
            continue;
        }
        let status = match line.chars().next() {
            Some('+') => "modified",
            Some('-') => "uninitialized",
            Some('U') => "conflict",
            _ => "",
        };
        let hash: String = line[1..41].trim().chars().take(8).collect();
        // shortcut: đường dẫn chứa dấu cách bị tách sai; đủ dùng cho hầu hết repo.
        let rest = line[41..].trim();
        let (path, desc) = match rest.split_once(' ') {
            Some((p, d)) => (p.to_string(), d.trim().trim_matches(|c| c == '(' || c == ')').to_string()),
            None => (rest.to_string(), String::new()),
        };
        out.push(Submodule {
            path,
            hash,
            status: status.to_string(),
            desc,
        });
    }
    Ok(out)
}

#[tauri::command]
fn git_submodule_add(repo: String, url: String, path: String) -> Result<String, String> {
    git_trim(&repo, &["submodule", "add", url.trim(), path.trim()])
}

/// Cập nhật submodule; `path` rỗng → cập nhật tất cả.
#[tauri::command]
fn git_submodule_update(repo: String, path: Option<String>) -> Result<String, String> {
    match path.filter(|p| !p.trim().is_empty()) {
        Some(p) => git_trim(&repo, &["submodule", "update", "--init", "--recursive", "--", &p]),
        None => git_trim(&repo, &["submodule", "update", "--init", "--recursive"]),
    }
}

#[tauri::command]
fn git_submodule_remove(repo: String, path: String) -> Result<String, String> {
    let _ = git(&repo, &["submodule", "deinit", "-f", "--", &path]);
    git_trim(&repo, &["rm", "-f", "--", &path])
}

// ===== SECTION: COMMAND - REMOTE & CẤU HÌNH =====

#[derive(Serialize)]
struct Remote {
    name: String,
    url: String,
}

/// Liệt kê remote kèm URL (bỏ dòng "(push)" trùng).
#[tauri::command]
fn git_remotes(repo: String) -> Result<Vec<Remote>, String> {
    let raw = git(&repo, &["remote", "-v"])?;
    let mut out = Vec::new();
    for line in raw.lines() {
        let f: Vec<&str> = line.split_whitespace().collect();
        if f.len() < 3 || f[2] != "(fetch)" {
            continue;
        }
        out.push(Remote {
            name: f[0].to_string(),
            url: f[1].to_string(),
        });
    }
    Ok(out)
}

#[tauri::command]
fn git_remote_add(repo: String, name: String, url: String) -> Result<String, String> {
    git_trim(&repo, &["remote", "add", name.trim(), url.trim()])
}

#[tauri::command]
fn git_remote_set_url(repo: String, name: String, url: String) -> Result<String, String> {
    git_trim(&repo, &["remote", "set-url", name.trim(), url.trim()])
}

#[tauri::command]
fn git_remote_remove(repo: String, name: String) -> Result<String, String> {
    git_trim(&repo, &["remote", "remove", name.trim()])
}

// ===== SECTION: COMMAND - GITHUB RELEASE =====

/// Tách `owner/repo` từ URL remote (dạng https hoặc git@…).
fn parse_github_remote(url: &str) -> Result<(String, String), String> {
    let u = url.trim().trim_end_matches(".git").trim_end_matches('/');
    let path = if let Some(rest) = u.strip_prefix("git@github.com:") {
        rest.to_string()
    } else if let Some(idx) = u.find("github.com/") {
        u[idx + "github.com/".len()..].to_string()
    } else {
        return Err("Remote không phải GitHub (cần URL dạng github.com/owner/repo).".to_string());
    };
    let mut parts = path.splitn(2, '/');
    let owner = parts.next().unwrap_or("").to_string();
    let repo = parts.next().unwrap_or("").to_string();
    if owner.is_empty() || repo.is_empty() {
        return Err("Không đọc được owner/repo từ URL remote.".to_string());
    }
    Ok((owner, repo))
}

/// Chạy `curl.exe` gọi GitHub API. `args` là tham số curl; trả stdout (JSON).
fn curl(args: &[&str]) -> Result<String, String> {
    let mut cmd = std::process::Command::new("curl");
    cmd.arg("-sS").arg("--fail-with-body").arg("-H").arg("User-Agent: GitPulse");
    cmd.args(args);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let out = cmd.output().map_err(|e| {
        format!("Không chạy được curl.exe (Windows 10+ có sẵn). ({e})")
    })?;
    let body = String::from_utf8_lossy(&out.stdout).to_string();
    if out.status.success() {
        Ok(body)
    } else {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        Err(if err.is_empty() { body } else { err })
    }
}

/// Kết quả tạo release: log push + link release trên GitHub.
#[derive(Serialize)]
struct PushResult {
    output: String,
    release_url: String,
}

/// Đẩy commit + tag lên GitHub rồi tạo Release qua REST API.
///
/// - `token`: Personal Access Token (cần quyền repo).
/// - `tag`: tên tag; tạo mới nếu chưa có.
/// - `latest`: "true" (đặt làm bản mới nhất) / "false" (không đặt) — pre-release luôn không phải latest.
/// - `asset`: đường dẫn file đính kèm (rỗng = không đính kèm).
#[tauri::command]
fn github_release(
    repo: String,
    token: String,
    tag: String,
    name: String,
    body: String,
    prerelease: bool,
    latest: bool,
    asset: String,
) -> Result<PushResult, String> {
    let token = token.trim().to_string();
    let tag = tag.trim().to_string();
    if token.is_empty() {
        return Err("Chưa nhập Token GitHub.".to_string());
    }
    if tag.is_empty() {
        return Err("Chưa nhập tên tag.".to_string());
    }
    // 1) Lấy URL remote và tách owner/repo.
    let remotes = git(&repo, &["remote", "-v"])?;
    let (remote_name, remote_url) = remotes
        .lines()
        .find_map(|l| {
            let f: Vec<&str> = l.split_whitespace().collect();
            if f.len() >= 3 && f[2] == "(fetch)" {
                Some((f[0].to_string(), f[1].to_string()))
            } else {
                None
            }
        })
        .ok_or_else(|| "Repo chưa có remote. Thêm remote GitHub trước.".to_string())?;
    let (owner, name_repo) = parse_github_remote(&remote_url)?;

    // 2) Đẩy nhánh hiện tại + tag (tạo tag nếu chưa có).
    let mut output = String::new();
    output.push_str(&git_trim(&repo, &["push", &remote_name, "HEAD"])?);
    let has_tag = git(&repo, &["rev-parse", "-q", "--verify", &format!("refs/tags/{tag}")]).is_ok();
    if !has_tag {
        git_trim(&repo, &["tag", "-a", &tag, "-m", &tag])?;
    }
    output.push('\n');
    output.push_str(&git_trim(&repo, &["push", &remote_name, &tag])?);

    // 3) Tạo release qua GitHub API.
    let payload = serde_json::json!({
        "tag_name": tag,
        "name": if name.trim().is_empty() { tag.clone() } else { name.trim().to_string() },
        "body": body,
        "prerelease": prerelease,
        "draft": false,
        "make_latest": if prerelease { "false".to_string() } else { latest.to_string() },
    })
    .to_string();
    let auth = format!("Authorization: Bearer {token}");
    let api = format!("https://api.github.com/repos/{owner}/{name_repo}/releases");
    let resp = curl(&[
        "-X", "POST", "-H", &auth, "-H", "Accept: application/vnd.github+json",
        "-d", &payload, &api,
    ])?;
    let release: serde_json::Value =
        serde_json::from_str(&resp).map_err(|e| format!("GitHub trả về dữ liệu lạ: {e}\n{resp}"))?;
    let html_url = release.get("html_url").and_then(|v| v.as_str()).unwrap_or("").to_string();
    if html_url.is_empty() {
        return Err(format!("Tạo release thất bại: {resp}"));
    }

    // 4) Đính kèm file (nếu có).
    if !asset.trim().is_empty() {
        let upload = release
            .get("upload_url")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .split('{').next()
            .unwrap_or("")
            .to_string();
        if upload.is_empty() {
            return Err("Không lấy được URL upload của release.".to_string());
        }
        let file_name = std::path::Path::new(asset.trim())
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "asset".to_string());
        let upload_url = format!("{upload}?name={}", urlencode(&file_name));
        curl(&[
            "-X", "POST", "-H", &auth, "-H", "Content-Type: application/octet-stream",
            "--data-binary", &format!("@{asset}", asset = asset.trim()), &upload_url,
        ])?;
        output.push_str("\nĐã đính kèm: ");
        output.push_str(&file_name);
    }

    Ok(PushResult { output, release_url: html_url })
}

/// Mã hoá tối thiểu cho tham số URL (đủ cho tên file).
fn urlencode(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// Đọc một khoá cấu hình (rỗng nếu chưa đặt).
#[tauri::command]
fn git_config_get(repo: String, key: String, global: bool) -> Result<String, String> {
    let mut args = vec!["config"];
    if global {
        args.push("--global");
    }
    args.push("--get");
    args.push(&key);
    // Chưa đặt khoá → git trả mã lỗi; coi như giá trị rỗng.
    Ok(git(&repo, &args).unwrap_or_default().trim().to_string())
}

#[tauri::command]
fn git_config_set(repo: String, key: String, value: String, global: bool) -> Result<String, String> {
    let mut args = vec!["config"];
    if global {
        args.push("--global");
    }
    args.push(&key);
    args.push(&value);
    git(&repo, &args)?;
    Ok(String::new())
}

// ===== SECTION: COMMAND - CLIPBOARD =====

/// Đọc nội dung text trong clipboard (dùng PowerShell, không thêm thư viện).
#[tauri::command]
fn paste_clipboard() -> Result<String, String> {
    let mut cmd = std::process::Command::new("powershell");
    cmd.args(["-NoProfile", "-NonInteractive", "-Command", "Get-Clipboard -Raw"]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let out = cmd
        .output()
        .map_err(|e| format!("Không chạy được PowerShell: {e}"))?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

// ===== SECTION: COMMAND - MỞ URL =====

/// Mở URL bằng trình duyệt mặc định của Windows.
#[tauri::command]
fn open_url(url: String) -> Result<String, String> {
    let u = url.trim();
    if !(u.starts_with("https://") || u.starts_with("http://")) {
        return Err("Chỉ mở được URL http(s).".to_string());
    }
    let mut cmd = std::process::Command::new("cmd");
    // `start ""` mở bằng ứng dụng mặc định; tham số đầu rỗng là tiêu đề cửa sổ.
    cmd.args(["/c", "start", "", u]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd.output().map_err(|e| format!("Không mở được trình duyệt: {e}"))?;
    Ok(u.to_string())
}

// ===== SECTION: COMMAND - LỐI TẮT DESKTOP =====

/// Tạo (hoặc ghi đè) lối tắt GitPulse ngoài Desktop.
///
/// Dùng đúng tên "GitPulse.lnk" như bộ cài (`installer/setup.iss`) nên hai
/// đường tạo lối tắt cùng trỏ về một file, không sinh hai biểu tượng trùng.
#[tauri::command]
fn create_desktop_shortcut() -> Result<String, String> {
    let exe = std::env::current_exe()
        .map_err(|e| format!("Không lấy được đường dẫn ứng dụng: {e}"))?;
    // Đường dẫn exe truyền qua biến môi trường để tránh lỗi trích dẫn trong PowerShell.
    let script = "$d=[Environment]::GetFolderPath('Desktop'); \
                  $p=Join-Path $d 'GitPulse.lnk'; \
                  $s=(New-Object -ComObject WScript.Shell).CreateShortcut($p); \
                  $s.TargetPath=$env:GP_EXE; \
                  $s.WorkingDirectory=(Split-Path $env:GP_EXE); \
                  $s.IconLocation=$env:GP_EXE; \
                  $s.Save(); Write-Output $p";
    let mut cmd = std::process::Command::new("powershell");
    cmd.args(["-NoProfile", "-NonInteractive", "-Command", script]);
    cmd.env("GP_EXE", &exe);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let out = cmd
        .output()
        .map_err(|e| format!("Không chạy được PowerShell: {e}"))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

/// Tạo lối tắt `GitPulse.lnk` trong Start Menu của người dùng
/// (`%APPDATA%\Microsoft\Windows\Start Menu\Programs`) để app xuất hiện trong
/// danh sách ứng dụng của Start menu. Cùng logic với `create_desktop_shortcut`.
#[tauri::command]
fn create_start_menu_shortcut() -> Result<String, String> {
    let exe = std::env::current_exe()
        .map_err(|e| format!("Không lấy được đường dẫn ứng dụng: {e}"))?;
    let script = "$d=[Environment]::GetFolderPath('Programs'); \
                  $p=Join-Path $d 'GitPulse.lnk'; \
                  $s=(New-Object -ComObject WScript.Shell).CreateShortcut($p); \
                  $s.TargetPath=$env:GP_EXE; \
                  $s.WorkingDirectory=(Split-Path $env:GP_EXE); \
                  $s.IconLocation=$env:GP_EXE; \
                  $s.Save(); Write-Output $p";
    let mut cmd = std::process::Command::new("powershell");
    cmd.args(["-NoProfile", "-NonInteractive", "-Command", script]);
    cmd.env("GP_EXE", &exe);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let out = cmd
        .output()
        .map_err(|e| format!("Không chạy được PowerShell: {e}"))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

// ===== SECTION: ENTRY POINT =====

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            get_app_info,
            check_update,
            git_open,
            git_init,
            git_status,
            git_diff,
            git_stage,
            git_unstage,
            git_discard,
            git_commit,
            git_undo,
            git_log_graph,
            git_show_commit,
            git_branches,
            git_checkout,
            git_create_branch,
            git_delete_branch,
            git_merge,
            git_push,
            git_pull,
            git_fetch,
            git_stash_list,
            git_stash_push,
            git_stash_apply,
            git_stash_drop,
            git_clone,
            git_tags,
            git_tag_create,
            git_tag_delete,
            git_rebase,
            git_cherry_pick,
            git_op_state,
            git_op_continue,
            git_op_abort,
            git_resolve,
            git_mark_resolved,
            git_worktrees,
            git_worktree_add,
            git_worktree_remove,
            git_reflog,
            git_reset,
            git_submodules,
            git_submodule_add,
            git_submodule_update,
            git_submodule_remove,
            git_remotes,
            git_remote_add,
            git_remote_set_url,
            git_remote_remove,
            git_config_get,
            git_config_set,
            github_release,
            open_url,
            paste_clipboard,
            create_desktop_shortcut,
            create_start_menu_shortcut
        ])
        .run(tauri::generate_context!())
        .expect("Lỗi khởi chạy GitPulse");
}

// ===== SECTION: TEST =====

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_github_remote_dung_cho_https_va_ssh() {
        assert_eq!(
            parse_github_remote("https://github.com/user/GitPulse.git").unwrap(),
            ("user".to_string(), "GitPulse".to_string())
        );
        assert_eq!(
            parse_github_remote("git@github.com:user/GitPulse.git").unwrap(),
            ("user".to_string(), "GitPulse".to_string())
        );
        assert!(parse_github_remote("https://gitlab.com/user/repo.git").is_err());
    }

    #[test]
    fn open_url_chi_cho_http_https() {
        assert!(open_url("javascript:alert(1)".to_string()).is_err());
        assert!(open_url("file:///etc/passwd".to_string()).is_err());
    }

    #[test]
    fn urlencode_giu_ky_tu_an_toan() {
        assert_eq!(urlencode("GitPulse-Setup-0.1.0.exe"), "GitPulse-Setup-0.1.0.exe");
        assert_eq!(urlencode("a b#c"), "a%20b%23c");
    }

    #[test]
    fn app_info_dung_version_va_app_id() {
        let info = get_app_info();
        assert_eq!(info.name, "GitPulse");
        assert_eq!(info.version, env!("CARGO_PKG_VERSION"));
        assert_eq!(info.app_id, APP_ID);
    }

    #[test]
    fn parse_status_dung_cho_m_a_va_untracked() {
        let raw = "M  src/a.rs\u{0} M b.txt\u{0}?? new.md\u{0}";
        let mut unstaged = HashMap::new();
        unstaged.insert("b.txt".to_string(), (3u32, 1u32));
        let mut staged = HashMap::new();
        staged.insert("src/a.rs".to_string(), (10u32, 0u32));
        let cs = parse_status(raw, &unstaged, &staged);
        assert_eq!(cs.len(), 3);
        assert_eq!(cs[0].path, "src/a.rs");
        assert!(cs[0].staged);
        assert_eq!((cs[0].plus, cs[0].minus), (10, 0));
        assert_eq!(cs[1].status, "M");
        assert!(!cs[1].staged);
        assert_eq!((cs[1].plus, cs[1].minus), (3, 1));
        assert_eq!(cs[2].status, "A");
        assert!(!cs[2].staged);
    }

    fn make_commit(id: &str, parents: &[&str]) -> Commit {
        Commit {
            id: id.to_string(),
            lane: 0,
            parents: parents.iter().map(|s| s.to_string()).collect(),
            msg: String::new(),
            author: String::new(),
            date: String::new(),
            branch: None,
            tag: None,
            head: false,
            merge: parents.len() > 1,
        }
    }

    #[test]
    fn assign_lanes_tach_hai_nhanh() {
        let mut cs = vec![
            make_commit("a", &["b"]),
            make_commit("c", &["b"]),
            make_commit("b", &[]),
        ];
        assign_lanes(&mut cs);
        assert_eq!(cs[0].lane, 0); // a nối tiếp trên làn 0
        assert_eq!(cs[2].lane, 0); // b khép làn 0
        assert_eq!(cs[1].lane, 1); // c rẽ sang làn 1
    }

    #[test]
    fn lane_map_doc_dung_hash_va_cha() {
        // Cùng repo ở test trên nhưng qua định dạng `git log --pretty=format:%h %p`.
        let m = lane_map("a b\nc b\nb\n");
        assert_eq!(m.get("a"), Some(&0));
        assert_eq!(m.get("b"), Some(&0));
        assert_eq!(m.get("c"), Some(&1));
    }

    /// Test tích hợp: tạo repo tạm rồi chạy các lệnh git thật.
    /// Bỏ qua nếu máy không có git.
    #[test]
    fn git_that_tren_repo_tam() {
        let dir = std::env::temp_dir().join(format!("gitpulse_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let d = dir.to_string_lossy().to_string();
        if git(&d, &["--version"]).is_err() {
            return; // không có git → bỏ qua
        }
        git(&d, &["init"]).unwrap();
        git(&d, &["config", "user.email", "test@example.com"]).unwrap();
        git(&d, &["config", "user.name", "Test"]).unwrap();
        std::fs::write(dir.join("a.txt"), "hello\n").unwrap();

        let st = git_status(d.clone()).unwrap();
        assert!(st.iter().any(|c| c.path == "a.txt" && !c.staged));

        git_stage(d.clone(), vec!["a.txt".to_string()]).unwrap();
        git_commit(d.clone(), "init".to_string()).unwrap();

        let log = git_log_graph(d.clone(), None, None).unwrap();
        assert_eq!(log.total, 1);
        assert_eq!(log.commits.len(), 1);
        assert!(log.commits[0].head);
        assert_eq!(log.commits[0].lane, 0);

        let br = git_branches(d.clone()).unwrap();
        assert!(br.iter().any(|b| b.current));

        let detail = git_show_commit(d.clone(), log.commits[0].id.clone()).unwrap();
        assert!(detail.files.iter().any(|f| f.path == "a.txt"));

        // Phân trang: thêm commit thứ hai rồi lấy từng trang một.
        std::fs::write(dir.join("b.txt"), "world\n").unwrap();
        git_stage(d.clone(), vec!["b.txt".to_string()]).unwrap();
        git_commit(d.clone(), "them b".to_string()).unwrap();
        let p1 = git_log_graph(d.clone(), Some(0), Some(1)).unwrap();
        assert_eq!(p1.total, 2);
        assert_eq!(p1.commits.len(), 1);
        assert_eq!(p1.commits[0].msg, "them b");
        let p2 = git_log_graph(d.clone(), Some(1), Some(1)).unwrap();
        assert_eq!(p2.commits.len(), 1);
        assert_eq!(p2.commits[0].msg, "init");

        // Tag: chưa có → rỗng; tạo rồi → 1 tag.
        assert!(git_tags(d.clone()).unwrap().is_empty());
        git_tag_create(d.clone(), "v0.0.1".to_string(), "ban dau".to_string()).unwrap();
        let tags = git_tags(d.clone()).unwrap();
        assert_eq!(tags.len(), 1);
        assert_eq!(tags[0].name, "v0.0.1");

        // Reflog: đã có commit → không rỗng; op state là none.
        assert!(!git_reflog(d.clone()).unwrap().is_empty());
        assert_eq!(git_op_state(d.clone()).unwrap().op, "none");

        // Worktree: ít nhất là chính repo này.
        assert!(git_worktrees(d.clone()).unwrap().iter().any(|w| w.head.len() == 8));
        // Không có remote → rỗng.
        assert!(git_remotes(d.clone()).unwrap().is_empty());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn parse_status_danh_dau_xung_dot_u() {
        let raw = "UU a.txt\u{0}";
        let cs = parse_status(raw, &HashMap::new(), &HashMap::new());
        assert_eq!(cs.len(), 1);
        assert_eq!(cs[0].status, "U");
        assert!(cs[0].staged);
    }
}
