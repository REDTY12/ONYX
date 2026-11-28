use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuickLink {
    pub title: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilterSubscription {
    pub name: String,
    pub url: String,
    pub enabled: bool,
    pub rule_count: usize,
    pub last_updated: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub title: String,
    pub url: String,
    pub visits: u32,
    pub last_visit: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomUserScript {
    pub id: u64,
    pub name: String,
    pub domain_pattern: String,
    pub enabled: bool,
    pub js_code: String,
    pub css_code: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub language: String,
    pub home_wallpaper: String,
    pub accent_color: String,
    pub show_home_brand: bool,
    pub show_tiles: bool,
    pub tiles_rows: u32,
    pub auto_update: bool,
    pub auto_pip: bool,
    pub workspace: usize,
    pub clock_font: String,
    pub clock_size: u32,
    pub clock_format: String,
    pub clock_seconds: bool,
    pub show_widgets: bool,
    pub first_run: bool,
    pub space_sessions: Vec<Vec<String>>,
    pub pending_session: Vec<String>,
    pub glass_intensity: String,
    pub compact_tabs: bool,
    pub zen_mode: bool,
    pub force_dark_web: bool,
    pub default_zoom_percent: u32,
    pub search_engine: String,
    pub custom_search_url: String,
    pub search_suggestions: bool,
    pub startup_mode: String,
    pub custom_homepage: String,
    pub restore_session: bool,
    pub last_session_urls: Vec<String>,
    pub proxy_mode: String,
    pub proxy_type: String,
    pub proxy_host: String,
    pub proxy_port: u16,
    pub proxy_username: String,
    pub proxy_password: String,
    pub proxy_bypass_rules: String,
    pub quic_enabled: bool,
    pub disable_ipv6: bool,
    pub custom_hosts_rules: String,
    pub doh_enabled: bool,
    pub doh_provider: String,
    pub doh_custom_url: String,
    pub webrtc_leak_protection: bool,
    pub dns_prefetch_enabled: bool,
    pub https_only_mode: bool,
    pub strip_tracking_params: bool,
    pub anti_fingerprint: bool,
    pub isolate_tab_storage: bool,
    pub block_camera: bool,
    pub block_microphone: bool,
    pub block_geolocation: bool,
    pub block_notifications: bool,
    pub user_agent_mode: String,
    pub custom_user_agent: String,
    pub send_do_not_track: bool,
    pub send_gpc: bool,
    pub cookie_policy: String,
    pub filter_subscriptions: Vec<FilterSubscription>,
    pub custom_blocked_domains: Vec<String>,
    pub warm_pool_limit: usize,
    pub auto_cryo_seconds: u64,
    pub smooth_scrolling: bool,
    pub page_preload: bool,
    pub v8_max_old_space_mb: u32,
    pub renderer_process_limit: u32,
    pub auto_trim_minutes: u64,
    pub hardware_acceleration: bool,
    pub download_directory: String,
    pub ext_dark_web: bool,
    pub ext_sponsor_shield: bool,
    pub ext_cookie_silence: bool,
    pub ext_clean_copy: bool,
    pub ext_studio_enabled: bool,
    pub unpacked_extension_paths: Vec<String>,
    pub custom_userscripts: Vec<CustomUserScript>,
    pub history: Vec<HistoryEntry>,
    pub quick_links: Vec<QuickLink>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            language: "ru".to_string(),
            home_wallpaper: String::new(),
            accent_color: "#0A84FF".to_string(),
            show_home_brand: true,
            show_tiles: true,
            tiles_rows: 1,
            auto_update: true,
            auto_pip: true,
            workspace: 0,
            clock_font: "sans".to_string(),
            clock_size: 46,
            clock_format: "24".to_string(),
            clock_seconds: false,
            show_widgets: true,
            first_run: true,
            space_sessions: vec![Vec::new(), Vec::new(), Vec::new()],
            pending_session: Vec::new(),
            glass_intensity: "standard".to_string(),
            compact_tabs: false,
            zen_mode: false,
            force_dark_web: false,
            default_zoom_percent: 100,
            search_engine: "duckduckgo".to_string(),
            custom_search_url: "https://duckduckgo.com/?q=%s".to_string(),
            search_suggestions: true,
            startup_mode: "home".to_string(),
            custom_homepage: "https://duckduckgo.com".to_string(),
            restore_session: false,
            last_session_urls: Vec::new(),
            proxy_mode: "none".to_string(),
            proxy_type: "http".to_string(),
            proxy_host: "127.0.0.1".to_string(),
            proxy_port: 8080,
            proxy_username: String::new(),
            proxy_password: String::new(),
            proxy_bypass_rules: "localhost, 127.0.0.1, ::1, *.local".to_string(),
            quic_enabled: true,
            disable_ipv6: false,
            custom_hosts_rules: String::new(),
            doh_enabled: true,
            doh_provider: "cloudflare".to_string(),
            doh_custom_url: "https://cloudflare-dns.com/dns-query".to_string(),
            webrtc_leak_protection: true,
            dns_prefetch_enabled: false,
            https_only_mode: true,
            strip_tracking_params: true,
            anti_fingerprint: true,
            isolate_tab_storage: false,
            block_camera: true,
            block_microphone: true,
            block_geolocation: true,
            block_notifications: true,
            user_agent_mode: "default".to_string(),
            custom_user_agent: String::new(),
            send_do_not_track: true,
            send_gpc: true,
            cookie_policy: "block_third_party".to_string(),
            filter_subscriptions: vec![
                FilterSubscription {
                    name: "EasyList".to_string(),
                    url: "https://easylist.to/easylist/easylist.txt".to_string(),
                    enabled: true,
                    rule_count: 142,
                    last_updated: "Встроенная база".to_string(),
                },
                FilterSubscription {
                    name: "EasyPrivacy".to_string(),
                    url: "https://easylist.to/easylist/easyprivacy.txt".to_string(),
                    enabled: true,
                    rule_count: 78,
                    last_updated: "Встроенная база".to_string(),
                },
                FilterSubscription {
                    name: "RU AdList (StevenBlack Hosts)".to_string(),
                    url: "https://raw.githubusercontent.com/StevenBlack/hosts/master/hosts".to_string(),
                    enabled: false,
                    rule_count: 0,
                    last_updated: "Не загружено".to_string(),
                },
            ],
            custom_blocked_domains: Vec::new(),
            warm_pool_limit: 2,
            auto_cryo_seconds: 900,
            smooth_scrolling: true,
            page_preload: false,
            v8_max_old_space_mb: 256,
            renderer_process_limit: 4,
            auto_trim_minutes: 5,
            hardware_acceleration: true,
            download_directory: Self::default_downloads_dir(),
            ext_dark_web: false,
            ext_sponsor_shield: true,
            ext_cookie_silence: true,
            ext_clean_copy: true,
            ext_studio_enabled: true,
            unpacked_extension_paths: Vec::new(),
            custom_userscripts: Vec::new(),
            history: Vec::new(),
            quick_links: vec![
                QuickLink {
                    title: "GitHub".to_string(),
                    url: "https://github.com".to_string(),
                },
                QuickLink {
                    title: "Rust Docs".to_string(),
                    url: "https://doc.rust-lang.org".to_string(),
                },
                QuickLink {
                    title: "Crates.io".to_string(),
                    url: "https://crates.io".to_string(),
                },
                QuickLink {
                    title: "Hacker News".to_string(),
                    url: "https://news.ycombinator.com".to_string(),
                },
                QuickLink {
                    title: "DuckDuckGo".to_string(),
                    url: "https://duckduckgo.com".to_string(),
                },
                QuickLink {
                    title: "Wikipedia".to_string(),
                    url: "https://ru.wikipedia.org".to_string(),
                },
            ],
        }
    }
}

fn copy_dir(from: &Path, to: &Path) {
    let entries = match fs::read_dir(from) {
        Ok(value) => value,
        Err(_) => return,
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let target = to.join(entry.file_name());
        if path.is_dir() {
            let _ = fs::create_dir_all(&target);
            copy_dir(&path, &target);
        } else if !target.exists() {
            let _ = fs::copy(&path, &target);
        }
    }
}

impl AppConfig {
    pub fn default_downloads_dir() -> String {
        if let Ok(profile) = std::env::var("USERPROFILE") {
            let mut p = PathBuf::from(profile);
            p.push("Downloads");
            return p.to_string_lossy().to_string();
        }
        let mut p = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        p.push("downloads");
        let _ = fs::create_dir_all(&p);
        p.to_string_lossy().to_string()
    }

    pub fn base_dir() -> PathBuf {
        if let Ok(exe) = std::env::current_exe() {
            if let Some(parent) = exe.parent() {
                return parent.to_path_buf();
            }
        }
        std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
    }

    pub fn migrate_legacy_data() {
        let base = Self::base_dir();
        let current = std::env::current_dir().unwrap_or_else(|_| base.clone());
        if base == current {
            return;
        }
        let target = base.join("data");
        if target.join("config.json").exists() {
            return;
        }
        let legacy = current.join("data");
        if !legacy.join("config.json").exists() {
            return;
        }
        let _ = fs::create_dir_all(&target);
        copy_dir(&legacy, &target);
    }

    pub fn config_path() -> PathBuf {
        let mut p = Self::base_dir();
        p.push("data");
        let _ = fs::create_dir_all(&p);
        p.push("config.json");
        p
    }

    pub fn profile_dir() -> PathBuf {
        Self::profile_dir_for(0)
    }

    pub fn profile_dir_for(workspace: usize) -> PathBuf {
        let mut p = Self::base_dir();
        p.push("data");
        if workspace == 0 {
            p.push("profile");
        } else {
            p.push(format!("profile_space{}", workspace));
        }
        let _ = fs::create_dir_all(&p);
        p
    }

    pub fn remote_filters_path() -> PathBuf {
        let mut p = Self::base_dir();
        p.push("data");
        let _ = fs::create_dir_all(&p);
        p.push("remote_filters.json");
        p
    }

    pub fn load_remote_domains() -> Vec<String> {
        let path = Self::remote_filters_path();
        if let Ok(raw) = fs::read_to_string(&path) {
            if let Ok(list) = serde_json::from_str::<Vec<String>>(&raw) {
                return list;
            }
        }
        Vec::new()
    }

    pub fn save_remote_domains(domains: &[String]) {
        let path = Self::remote_filters_path();
        if let Ok(json) = serde_json::to_string(domains) {
            let _ = fs::write(path, json);
        }
    }

    pub fn load() -> Self {
        Self::migrate_legacy_data();
        let path = Self::config_path();
        if let Ok(raw) = fs::read_to_string(&path) {
            if let Ok(mut cfg) = serde_json::from_str::<AppConfig>(&raw) {
                cfg.quick_links.retain(|l| {
                    !l.url.starts_with("onyx://customize") && !l.url.starts_with("onyx://memory")
                });
                return cfg;
            }
        }
        let cfg = Self::default();
        cfg.save();
        cfg
    }

    pub fn save(&self) {
        let path = Self::config_path();
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(path, json);
        }
    }

    pub fn record_history(&mut self, title: &str, url: &str) {
        let clean = url.trim();
        if clean.is_empty()
            || !(clean.starts_with("http://") || clean.starts_with("https://"))
            || clean.starts_with("https://onyx")
        {
            return;
        }
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let title_clean = title.trim();

        if let Some(entry) = self.history.iter_mut().find(|e| e.url == clean) {
            entry.visits = entry.visits.saturating_add(1);
            entry.last_visit = now;
            if !title_clean.is_empty() {
                entry.title = title_clean.to_string();
            }
        } else {
            self.history.push(HistoryEntry {
                title: if title_clean.is_empty() {
                    clean.to_string()
                } else {
                    title_clean.to_string()
                },
                url: clean.to_string(),
                visits: 1,
                last_visit: now,
            });
        }

        self.history.sort_by(|a, b| b.last_visit.cmp(&a.last_visit));
        if self.history.len() > 300 {
            self.history.truncate(300);
        }
    }

    pub fn history_for_ui(&self) -> Vec<HistoryEntry> {
        self.history.iter().take(120).cloned().collect()
    }

    pub fn bar_height(&self) -> f64 {
        if self.zen_mode {
            0.0
        } else if self.compact_tabs {
            74.0
        } else {
            86.0
        }
    }

    pub fn resolved_user_agent(&self) -> Option<String> {
        match self.user_agent_mode.as_str() {
            "chrome_win" => Some("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36".to_string()),
            "safari_mac" => Some("Mozilla/5.0 (Macintosh; Intel Mac OS X 14_7_1) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.1 Safari/605.1.15".to_string()),
            "firefox" => Some("Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:133.0) Gecko/20100101 Firefox/133.0".to_string()),
            "custom" => {
                let trimmed = self.custom_user_agent.trim();
                if trimmed.is_empty() {
                    None
                } else {
                    Some(trimmed.to_string())
                }
            }
            _ => None,
        }
    }

    pub fn resolved_doh_template(&self) -> String {
        match self.doh_provider.as_str() {
            "google" => "https://dns.google/dns-query".to_string(),
            "quad9" => "https://dns.quad9.net/dns-query".to_string(),
            "adguard" => "https://dns.adguard-dns.com/dns-query".to_string(),
            "custom" => {
                let t = self.doh_custom_url.trim();
                if t.is_empty() {
                    "https://cloudflare-dns.com/dns-query".to_string()
                } else {
                    t.to_string()
                }
            }
            _ => "https://cloudflare-dns.com/dns-query".to_string(),
        }
    }
}
