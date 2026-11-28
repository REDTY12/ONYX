use crate::config::{AppConfig, QuickLink};
use serde::Serialize;
use std::ffi::{c_char, c_int, c_uchar, c_void, CString};
use std::fs;
use std::path::{Path, PathBuf};

#[cfg(target_os = "windows")]
#[link(name = "winsqlite3", kind = "raw-dylib")]
extern "system" {
    fn sqlite3_open_v2(
        filename: *const c_char,
        db: *mut *mut c_void,
        flags: c_int,
        vfs: *const c_char,
    ) -> c_int;
    fn sqlite3_prepare_v2(
        db: *mut c_void,
        sql: *const c_char,
        n: c_int,
        stmt: *mut *mut c_void,
        tail: *mut *const c_char,
    ) -> c_int;
    fn sqlite3_step(stmt: *mut c_void) -> c_int;
    fn sqlite3_column_text(stmt: *mut c_void, col: c_int) -> *const c_uchar;
    fn sqlite3_finalize(stmt: *mut c_void) -> c_int;
    fn sqlite3_close(db: *mut c_void) -> c_int;
}

#[derive(Debug, Clone, Serialize)]
pub struct ImportSource {
    pub id: String,
    pub name: String,
    pub bookmarks: usize,
    pub history: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct ImportResult {
    pub bookmarks: usize,
    pub history: usize,
    pub passwords: usize,
    pub message: String,
}

fn local_appdata() -> Option<PathBuf> {
    std::env::var("LOCALAPPDATA").ok().map(PathBuf::from)
}

fn roaming_appdata() -> Option<PathBuf> {
    std::env::var("APPDATA").ok().map(PathBuf::from)
}

pub fn scan() -> Vec<ImportSource> {
    let mut sources = Vec::new();
    let chromium = [
        ("chrome", "Google Chrome", "Google\\Chrome\\User Data"),
        ("edge", "Microsoft Edge", "Microsoft\\Edge\\User Data"),
        ("brave", "Brave", "BraveSoftware\\Brave-Browser\\User Data"),
        ("yandex", "Яндекс.Браузер", "Yandex\\YandexBrowser\\User Data"),
    ];
    if let Some(base) = local_appdata() {
        for (id, name, rel) in chromium {
            let root = base.join(rel).join("Default");
            if root.join("Bookmarks").exists() || root.join("History").exists() {
                sources.push(ImportSource {
                    id: id.to_string(),
                    name: name.to_string(),
                    bookmarks: count_chromium_bookmarks(&root.join("Bookmarks")),
                    history: count_sqlite_rows(&root.join("History"), "SELECT COUNT(*) FROM urls"),
                });
            }
        }
    }
    if let Some(base) = roaming_appdata() {
        let profiles = base.join("Mozilla").join("Firefox").join("Profiles");
        if let Ok(entries) = fs::read_dir(&profiles) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.join("places.sqlite").exists() {
                    sources.push(ImportSource {
                        id: format!("firefox:{}", path.display()),
                        name: format!(
                            "Mozilla Firefox ({})",
                            path.file_name()
                                .map(|n| n.to_string_lossy().to_string())
                                .unwrap_or_default()
                        ),
                        bookmarks: count_sqlite_rows(
                            &path.join("places.sqlite"),
                            "SELECT COUNT(*) FROM moz_bookmarks WHERE type = 1",
                        ),
                        history: count_sqlite_rows(
                            &path.join("places.sqlite"),
                            "SELECT COUNT(*) FROM moz_places",
                        ),
                    });
                }
            }
        }
    }
    sources
}

fn count_chromium_bookmarks(path: &Path) -> usize {
    let raw = match fs::read_to_string(path) {
        Ok(value) => value,
        Err(_) => return 0,
    };
    let json: serde_json::Value = match serde_json::from_str(&raw) {
        Ok(value) => value,
        Err(_) => return 0,
    };
    let mut count = 0usize;
    collect_chromium_nodes(json.get("roots"), &mut count);
    count
}

fn collect_chromium_nodes(value: Option<&serde_json::Value>, count: &mut usize) {
    let node = match value {
        Some(node) => node,
        None => return,
    };
    if let Some(children) = node.get("children").and_then(|c| c.as_array()) {
        for child in children {
            if child.get("type").and_then(|t| t.as_str()) == Some("url") {
                *count += 1;
            }
            collect_chromium_nodes(Some(child), count);
        }
    }
    if let Some(obj) = node.as_object() {
        if !obj.contains_key("children") {
            for child in obj.values() {
                collect_chromium_nodes(Some(child), count);
            }
        }
    }
}

#[cfg(target_os = "windows")]
fn open_sqlite(path: &Path) -> Option<*mut c_void> {
    let temp = std::env::temp_dir().join(format!(
        "onyx-import-{}.db",
        std::process::id() as u64 + path
            .file_name()
            .map(|n| n.to_string_lossy().len() as u64)
            .unwrap_or(0)
    ));
    if fs::copy(path, &temp).is_err() {
        return None;
    }
    let cpath = CString::new(temp.to_string_lossy().to_string()).ok()?;
    let mut db: *mut c_void = std::ptr::null_mut();
    let rc = unsafe { sqlite3_open_v2(cpath.as_ptr(), &mut db, 0x0000_0001, std::ptr::null()) };
    let _ = fs::remove_file(&temp);
    if rc != 0 || db.is_null() {
        return None;
    }
    Some(db)
}

#[cfg(target_os = "windows")]
fn sqlite_query(db: *mut c_void, sql: &str) -> Vec<(String, String)> {
    let mut rows = Vec::new();
    let c_sql = match CString::new(sql) {
        Ok(value) => value,
        Err(_) => return rows,
    };
    let mut stmt: *mut c_void = std::ptr::null_mut();
    let rc = unsafe {
        sqlite3_prepare_v2(db, c_sql.as_ptr(), -1, &mut stmt, std::ptr::null_mut())
    };
    if rc != 0 || stmt.is_null() {
        return rows;
    }
    loop {
        let step = unsafe { sqlite3_step(stmt) };
        if step != 100 {
            break;
        }
        let url_ptr = unsafe { sqlite3_column_text(stmt, 0) };
        let title_ptr = unsafe { sqlite3_column_text(stmt, 1) };
        let url = read_c_text(url_ptr);
        let title = read_c_text(title_ptr);
        if !url.is_empty() {
            rows.push((url, title));
        }
        if rows.len() >= 400 {
            break;
        }
    }
    unsafe {
        sqlite3_finalize(stmt);
    }
    rows
}

#[cfg(target_os = "windows")]
fn read_c_text(ptr: *const c_uchar) -> String {
    if ptr.is_null() {
        return String::new();
    }
    unsafe {
        let mut len = 0usize;
        while *ptr.add(len) != 0 && len < 8192 {
            len += 1;
        }
        let slice = std::slice::from_raw_parts(ptr, len);
        String::from_utf8_lossy(slice).to_string()
    }
}

#[cfg(target_os = "windows")]
fn close_sqlite(db: *mut c_void) {
    unsafe {
        sqlite3_close(db);
    }
}

fn count_sqlite_rows(path: &Path, sql: &str) -> usize {
    #[cfg(target_os = "windows")]
    {
        if let Some(db) = open_sqlite(path) {
            let rows = sqlite_query(db, sql);
            close_sqlite(db);
            if let Some((value, _)) = rows.first() {
                return value.parse().unwrap_or(0);
            }
            let path_str = path.to_string_lossy().to_string();
            if let Some(db) = open_sqlite(Path::new(&path_str)) {
                let rows = sqlite_query(db, sql);
                close_sqlite(db);
                if let Some((value, _)) = rows.first() {
                    return value.parse().unwrap_or(0);
                }
            }
        }
        0
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (path, sql);
        0
    }
}

fn sqlite_pairs(path: &Path, sql: &str) -> Vec<(String, String)> {
    #[cfg(target_os = "windows")]
    {
        if let Some(db) = open_sqlite(path) {
            let rows = sqlite_query(db, sql);
            close_sqlite(db);
            return rows;
        }
        Vec::new()
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (path, sql);
        Vec::new()
    }
}

fn chromium_root(base: &Path, id: &str) -> Option<PathBuf> {
    if id.starts_with("firefox:") {
        let path = PathBuf::from(id.trim_start_matches("firefox:"));
        return Some(path);
    }
    let base = base.to_path_buf();
    let rel = match id {
        "chrome" => "Google\\Chrome\\User Data",
        "edge" => "Microsoft\\Edge\\User Data",
        "brave" => "BraveSoftware\\Brave-Browser\\User Data",
        "yandex" => "Yandex\\YandexBrowser\\User Data",
        _ => return None,
    };
    Some(base.join(rel).join("Default"))
}

pub fn import_source(config: &mut AppConfig, id: &str, want_bookmarks: bool, want_history: bool) -> ImportResult {
    let mut bookmarks = 0usize;
    let mut history = 0usize;
    let mut message = String::new();

    if id.starts_with("firefox:") {
        let profile = PathBuf::from(id.trim_start_matches("firefox:"));
        if want_bookmarks {
            let rows = sqlite_pairs(
                &profile.join("places.sqlite"),
                "SELECT p.url, b.title FROM moz_bookmarks b JOIN moz_places p ON b.fk = p.id WHERE b.type = 1 LIMIT 400",
            );
            bookmarks = merge_bookmarks(config, rows);
        }
        if want_history {
            let rows = sqlite_pairs(
                &profile.join("places.sqlite"),
                "SELECT url, title FROM moz_places WHERE title IS NOT NULL AND title <> '' ORDER BY last_visit_date DESC LIMIT 300",
            );
            history = merge_history(config, rows);
        }
    } else {
        let base = std::env::var("LOCALAPPDATA").unwrap_or_default();
        if let Some(root) = chromium_root(Path::new(&base), id) {
            if want_bookmarks {
                let rows = read_chromium_bookmarks(&root.join("Bookmarks"));
                bookmarks = merge_bookmarks(config, rows);
            }
            if want_history {
                let rows = sqlite_pairs(
                    &root.join("History"),
                    "SELECT url, title FROM urls ORDER BY last_visit_time DESC LIMIT 300",
                );
                history = merge_history(config, rows);
            }
        } else {
            message = String::from("Профиль не найден");
        }
    }

    config.save();
    if message.is_empty() {
        message = format!("Импортировано закладок: {}, истории: {}", bookmarks, history);
    }
    ImportResult {
        bookmarks,
        history,
        passwords: 0,
        message,
    }
}

fn read_chromium_bookmarks(path: &Path) -> Vec<(String, String)> {
    let raw = match fs::read_to_string(path) {
        Ok(value) => value,
        Err(_) => return Vec::new(),
    };
    let json: serde_json::Value = match serde_json::from_str(&raw) {
        Ok(value) => value,
        Err(_) => return Vec::new(),
    };
    let mut out = Vec::new();
    walk_chromium(json.get("roots"), &mut out);
    out
}

fn walk_chromium(value: Option<&serde_json::Value>, out: &mut Vec<(String, String)>) {
    let node = match value {
        Some(node) => node,
        None => return,
    };
    if node.get("type").and_then(|t| t.as_str()) == Some("url") {
        if let Some(url) = node.get("url").and_then(|u| u.as_str()) {
            let title = node
                .get("name")
                .and_then(|n| n.as_str())
                .unwrap_or(url)
                .to_string();
            out.push((url.to_string(), title));
        }
    }
    if let Some(children) = node.get("children").and_then(|c| c.as_array()) {
        for child in children {
            walk_chromium(Some(child), out);
        }
    }
    if let Some(obj) = node.as_object() {
        if !obj.contains_key("children") {
            for child in obj.values() {
                walk_chromium(Some(child), out);
            }
        }
    }
}

fn normalize_url(url: &str) -> Option<String> {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        Some(trimmed.to_string())
    } else if trimmed.starts_with("javascript:")
        || trimmed.starts_with("chrome://")
        || trimmed.starts_with("about:")
        || trimmed.starts_with("place:")
    {
        None
    } else if trimmed.contains('.') {
        Some(format!("https://{}", trimmed))
    } else {
        None
    }
}

fn merge_bookmarks(config: &mut AppConfig, rows: Vec<(String, String)>) -> usize {
    let mut added = 0usize;
    for (url, title) in rows {
        let clean = match normalize_url(&url) {
            Some(value) => value,
            None => continue,
        };
        if config.quick_links.iter().any(|link| link.url == clean) {
            continue;
        }
        if config.quick_links.len() >= 60 {
            break;
        }
        config.quick_links.push(QuickLink {
            title: if title.trim().is_empty() {
                clean.clone()
            } else {
                title
            },
            url: clean,
        });
        added += 1;
    }
    added
}

fn merge_history(config: &mut AppConfig, rows: Vec<(String, String)>) -> usize {
    let mut added = 0usize;
    for (url, title) in rows {
        if normalize_url(&url).is_none() {
            continue;
        }
        config.record_history(&title, &url);
        added += 1;
    }
    added
}

pub fn import_passwords_csv(config: &mut AppConfig, path: &Path) -> ImportResult {
    let raw = match fs::read_to_string(path) {
        Ok(value) => value,
        Err(_) => {
            return ImportResult {
                bookmarks: 0,
                history: 0,
                passwords: 0,
                message: String::from("Файл не найден"),
            }
        }
    };
    let mut entries = Vec::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("name,") || trimmed.starts_with("url,") {
            continue;
        }
        let fields = parse_csv_line(trimmed);
        if fields.len() < 4 {
            continue;
        }
        entries.push(serde_json::json!({
            "name": fields[0],
            "url": fields[1],
            "username": fields[2],
            "password": fields[3]
        }));
    }
    let count = entries.len();
    let payload = serde_json::to_vec(&entries).unwrap_or_default();
    let mut dir = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    dir.push("data");
    let _ = fs::create_dir_all(&dir);
    let stored = crate::crypto::protect(&payload).unwrap_or(payload);
    let _ = fs::write(dir.join("logins.bin"), stored);
    config.save();
    ImportResult {
        bookmarks: 0,
        history: 0,
        passwords: count,
        message: format!("Импортировано паролей: {}", count),
    }
}

pub fn import_bookmarks_html(config: &mut AppConfig, path: &Path) -> ImportResult {
    let raw = match fs::read_to_string(path) {
        Ok(value) => value,
        Err(_) => {
            return ImportResult {
                bookmarks: 0,
                history: 0,
                passwords: 0,
                message: String::from("Файл не найден"),
            }
        }
    };
    let mut rows = Vec::new();
    let mut rest = raw.as_str();
    while let Some(start) = rest.find("<a ") {
        let tail = &rest[start..];
        let end = match tail.find("</a>") {
            Some(value) => value,
            None => break,
        };
        let tag = &tail[..end + 4];
        if let Some(href_pos) = tag.find("href=\"") {
            let after = &tag[href_pos + 6..];
            if let Some(quote) = after.find('"') {
                let url = after[..quote].to_string();
                let text_start = tag.find('>').map(|value| value + 1).unwrap_or(0);
                let text_end = tag.rfind("</a>").unwrap_or(tag.len());
                let title = tag[text_start..text_end]
                    .replace("&amp;", "&")
                    .replace("&lt;", "<")
                    .replace("&gt;", ">")
                    .trim()
                    .to_string();
                rows.push((url, title));
            }
        }
        rest = &tail[end + 4..];
    }
    let count = merge_bookmarks(config, rows);
    config.save();
    ImportResult {
        bookmarks: count,
        history: 0,
        passwords: 0,
        message: format!("Импортировано закладок: {}", count),
    }
}

fn parse_csv_line(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;
    let mut chars = line.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '"' => {
                if in_quotes && chars.peek() == Some(&'"') {
                    current.push('"');
                    chars.next();
                } else {
                    in_quotes = !in_quotes;
                }
            }
            ',' if !in_quotes => {
                fields.push(std::mem::take(&mut current));
            }
            _ => current.push(ch),
        }
    }
    fields.push(current);
    fields
}
