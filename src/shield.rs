use crate::config::AppConfig;
use std::collections::HashSet;
use url::Url;

pub const TRACKING_PARAMS: &[&str] = &[
    "utm_source",
    "utm_medium",
    "utm_campaign",
    "utm_term",
    "utm_content",
    "utm_id",
    "fbclid",
    "gclid",
    "yclid",
    "ysclid",
    "_ga",
    "_gl",
    "mc_cid",
    "mc_eid",
    "igshid",
    "si",
    "spm",
    "msclkid",
    "twclid",
];

pub const BLOCKED_DOMAINS: &[&str] = &[
    "doubleclick.net",
    "googlesyndication.com",
    "googleadservices.com",
    "google-analytics.com",
    "googletagmanager.com",
    "googletagservices.com",
    "adservice.google.com",
    "pagead2.googlesyndication.com",
    "tpc.googlesyndication.com",
    "mc.yandex.ru",
    "an.yandex.ru",
    "bs.yandex.ru",
    "yandexadexchange.net",
    "awaps.yandex.net",
    "appmetrica.yandex.ru",
    "top-fwz1.mail.ru",
    "ad.mail.ru",
    "rs.mail.ru",
    "target.my.com",
    "vk-portal.net",
    "ads.vk.com",
    "connect.facebook.net",
    "graph.facebook.com",
    "an.facebook.com",
    "pixel.facebook.com",
    "analytics.tiktok.com",
    "ads-api.tiktok.com",
    "business-api.tiktok.com",
    "ads-twitter.com",
    "analytics.twitter.com",
    "static.ads-twitter.com",
    "t.co",
    "sentry.io",
    "browser.sentry-cdn.com",
    "js.sentry-cdn.com",
    "hotjar.com",
    "static.hotjar.com",
    "vars.hotjar.com",
    "script.hotjar.com",
    "criteo.com",
    "criteo.net",
    "static.criteo.net",
    "gum.criteo.com",
    "taboola.com",
    "trc.taboola.com",
    "cdn.taboola.com",
    "outbrain.com",
    "widgets.outbrain.com",
    "odb.outbrain.com",
    "adnxs.com",
    "ib.adnxs.com",
    "secure.adnxs.com",
    "rubiconproject.com",
    "fastlane.rubiconproject.com",
    "openx.net",
    "us-u.openx.net",
    "pubmatic.com",
    "ads.pubmatic.com",
    "hbopenbid.pubmatic.com",
    "casalemedia.com",
    "as-sec.casalemedia.com",
    "smartadserver.com",
    "adform.net",
    "track.adform.net",
    "teads.tv",
    "a.teads.tv",
    "moatads.com",
    "z.moatads.com",
    "doubleverify.com",
    "tps.doubleverify.com",
    "adsafeprotected.com",
    "pixel.adsafeprotected.com",
    "scorecardresearch.com",
    "sb.scorecardresearch.com",
    "b.scorecardresearch.com",
    "quantserve.com",
    "pixel.quantserve.com",
    "secure.quantserve.com",
    "chartbeat.com",
    "static.chartbeat.com",
    "ping.chartbeat.net",
    "newrelic.com",
    "js-agent.newrelic.com",
    "bam.nr-data.net",
    "datadoghq-browser-agent.com",
    "browser-intake-datadoghq.com",
    "mixpanel.com",
    "api-js.mixpanel.com",
    "cdn.mxpnl.com",
    "amplitude.com",
    "api.amplitude.com",
    "api2.amplitude.com",
    "cdn.amplitude.com",
    "segment.io",
    "segment.com",
    "api.segment.io",
    "cdn.segment.com",
    "fullstory.com",
    "rs.fullstory.com",
    "edge.fullstory.com",
    "clarity.ms",
    "www.clarity.ms",
    "c.clarity.ms",
    "mouseflow.com",
    "cdn.mouseflow.com",
    "crazyegg.com",
    "script.crazyegg.com",
    "logrocket.io",
    "cdn.logrocket.io",
    "r.lr-ingest.io",
    "bugsnag.com",
    "notify.bugsnag.com",
    "d2wy8f7a9ursnm.cloudfront.net",
    "rollbar.com",
    "api.rollbar.com",
    "heapanalytics.com",
    "cdn.heapanalytics.com",
    "intercom.io",
    "widget.intercom.io",
    "api-iam.intercom.io",
    "hubspot.com",
    "js.hs-analytics.net",
    "js.hsadspixel.net",
    "track.hubspot.com",
    "pardot.com",
    "pi.pardot.com",
    "marketo.net",
    "munchkin.marketo.net",
    "optimizely.com",
    "cdn.optimizely.com",
    "logx.optimizely.com",
    "vwo.com",
    "dev.visualwebsiteoptimizer.com",
    "appsflyer.com",
    "t.appsflyer.com",
    "adjust.com",
    "app.adjust.com",
    "branch.io",
    "api2.branch.io",
    "cdn.branch.io",
    "onesignal.com",
    "cdn.onesignal.com",
    "pushwoosh.com",
    "cleverpush.com",
    "mgid.com",
    "jsc.mgid.com",
    "revcontent.com",
    "trends.revcontent.com",
    "adroll.com",
    "s.adroll.com",
    "d.adroll.com",
    "amazon-adsystem.com",
    "aax.amazon-adsystem.com",
    "c.amazon-adsystem.com",
    "fls-na.amazon-adsystem.com",
    "advertising.com",
    "adtech.de",
    "adition.com",
    "yieldmo.com",
    "sharethrough.com",
    "triplelift.com",
    "3lift.com",
    "tlx.3lift.com",
    "bidswitch.net",
    "x.bidswitch.net",
    "lijit.com",
    "ap.lijit.com",
    "sonobi.com",
    "apex.go.sonobi.com",
    "media.net",
    "contextual.media.net",
    "zemanta.com",
    "b1h.zemanta.com",
    "adsrvr.org",
    "match.adsrvr.org",
    "insight.adsrvr.org",
    "demdex.net",
    "dpm.demdex.net",
    "omtrdc.net",
    "2o7.net",
    "everesttech.net",
    "krxd.net",
    "beacon.krxd.net",
    "bluekai.com",
    "tags.bluekai.com",
    "exelator.com",
    "loadm.exelator.com",
    "rlcdn.com",
    "idsync.rlcdn.com",
    "tapad.com",
    "pixel.tapad.com",
    "liveramp.com",
    "pippio.com",
];

pub fn sanitize_url(raw: &str, config: &AppConfig) -> (String, usize) {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return ("onyx://home".to_string(), 0);
    }
    if trimmed.starts_with("onyx://") {
        let lower = trimmed.to_lowercase();
        if lower.starts_with("onyx://customize") || lower.starts_with("onyx://memory") {
            return ("onyx://settings".to_string(), 0);
        }
        return (lower, 0);
    }

    let mut candidate = if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        trimmed.to_string()
    } else if !trimmed.contains(' ')
        && (trimmed.contains('.') || trimmed.starts_with("localhost"))
    {
        format!("https://{}", trimmed)
    } else {
        let encoded: String = url::form_urlencoded::byte_serialize(trimmed.as_bytes()).collect();
        let search_url = match config.search_engine.as_str() {
            "google" => format!("https://www.google.com/search?q={}", encoded),
            "yandex" => format!("https://ya.ru/search/?text={}", encoded),
            "brave" => format!("https://search.brave.com/search?q={}", encoded),
            "bing" => format!("https://www.bing.com/search?q={}", encoded),
            "custom" => {
                if config.custom_search_url.contains("%s") {
                    config.custom_search_url.replace("%s", &encoded)
                } else {
                    format!("{}{}", config.custom_search_url, encoded)
                }
            }
            _ => format!("https://duckduckgo.com/?q={}", encoded),
        };
        return (search_url, 0);
    };

    if config.https_only_mode && candidate.starts_with("http://") {
        let is_local = candidate.starts_with("http://localhost")
            || candidate.starts_with("http://127.0.0.1")
            || candidate.starts_with("http://[::1]");
        if !is_local {
            candidate = candidate.replacen("http://", "https://", 1);
        }
    }

    if !config.strip_tracking_params {
        return (candidate, 0);
    }

    if let Ok(mut parsed) = Url::parse(&candidate) {
        let mut removed = 0usize;
        let pairs: Vec<(String, String)> = parsed
            .query_pairs()
            .filter(|(k, _)| {
                let key_lower = k.to_lowercase();
                let is_tracker = TRACKING_PARAMS.iter().any(|&tp| tp == key_lower)
                    || key_lower.starts_with("utm_");
                if is_tracker {
                    removed += 1;
                    false
                } else {
                    true
                }
            })
            .map(|(k, v)| (k.into_owned(), v.into_owned()))
            .collect();

        if removed > 0 {
            if pairs.is_empty() {
                parsed.set_query(None);
            } else {
                let mut serializer = url::form_urlencoded::Serializer::new(String::new());
                for (k, v) in pairs {
                    serializer.append_pair(&k, &v);
                }
                let q = serializer.finish();
                parsed.set_query(Some(&q));
            }
        }
        (parsed.into(), removed)
    } else {
        (candidate, 0)
    }
}

pub fn should_block_url(
    target_url: &str,
    custom_domains: &[String],
    remote_domains: &[String],
) -> bool {
    if target_url.starts_with("onyx://")
        || target_url.starts_with("data:")
        || target_url.starts_with("about:")
    {
        return false;
    }
    if let Ok(parsed) = Url::parse(target_url) {
        if let Some(host) = parsed.host_str() {
            let h = host.to_lowercase();
            for &domain in BLOCKED_DOMAINS {
                let d = domain.to_lowercase();
                if h == d || h.ends_with(&format!(".{}", d)) {
                    return true;
                }
            }
            for custom in custom_domains {
                let d = custom.trim().to_lowercase();
                if !d.is_empty() && (h == d || h.ends_with(&format!(".{}", d))) {
                    return true;
                }
            }
            for remote in remote_domains {
                let d = remote.trim().to_lowercase();
                if !d.is_empty() && (h == d || h.ends_with(&format!(".{}", d))) {
                    return true;
                }
            }
        }
    }
    false
}

pub fn parse_filter_list_domains(raw_text: &str) -> Vec<String> {
    let mut set = HashSet::new();
    for line in raw_text.lines() {
        let t = line.trim();
        if t.is_empty() || t.starts_with('!') || t.starts_with('#') || t.starts_with('[') {
            continue;
        }
        if let Some(rest) = t.strip_prefix("||") {
            let end = rest
                .find(|c: char| c == '^' || c == '/' || c == '$' || c == '*')
                .unwrap_or(rest.len());
            let domain = rest[..end].trim().to_lowercase();
            if is_valid_domain(&domain) {
                set.insert(domain);
            }
        } else if t.starts_with("0.0.0.0 ") || t.starts_with("127.0.0.1 ") {
            let parts: Vec<&str> = t.split_whitespace().collect();
            if parts.len() >= 2 {
                let domain = parts[1].trim().to_lowercase();
                if domain != "localhost"
                    && domain != "0.0.0.0"
                    && is_valid_domain(&domain)
                {
                    set.insert(domain);
                }
            }
        } else if is_valid_domain(t) {
            set.insert(t.to_lowercase());
        }
    }
    let mut out: Vec<String> = set.into_iter().collect();
    out.sort();
    if out.len() > 3000 {
        out.truncate(3000);
    }
    out
}

fn is_valid_domain(d: &str) -> bool {
    d.len() >= 4
        && d.contains('.')
        && !d.contains(' ')
        && !d.contains('/')
        && !d.contains('*')
        && !d.contains(':')
        && d.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-')
}

pub fn build_site_init_script(
    config: &AppConfig,
    remote_domains: &[String],
    tab_id: u64,
    initial_scroll_y: f64,
) -> String {
    let mut all_domains: Vec<String> = BLOCKED_DOMAINS.iter().map(|s| s.to_lowercase()).collect();
    for d in &config.custom_blocked_domains {
        let clean = d.trim().to_lowercase();
        if !clean.is_empty() {
            all_domains.push(clean);
        }
    }
    for d in remote_domains.iter().take(1500) {
        let clean = d.trim().to_lowercase();
        if !clean.is_empty() {
            all_domains.push(clean);
        }
    }
    let domains_json = serde_json::to_string(&all_domains).unwrap_or_else(|_| "[]".to_string());
    let userscripts_json = if config.ext_studio_enabled {
        serde_json::to_string(&config.custom_userscripts).unwrap_or_else(|_| "[]".to_string())
    } else {
        "[]".to_string()
    };

    let send_dnt = if config.send_do_not_track { "true" } else { "false" };
    let send_gpc = if config.send_gpc { "true" } else { "false" };
    let webrtc_protect = if config.webrtc_leak_protection { "true" } else { "false" };
    let block_all_cookies = if config.cookie_policy == "block_all" { "true" } else { "false" };
    let anti_fp = if config.anti_fingerprint { "true" } else { "false" };
    let block_cam = if config.block_camera { "true" } else { "false" };
    let block_mic = if config.block_microphone { "true" } else { "false" };
    let block_geo = if config.block_geolocation { "true" } else { "false" };
    let block_notif = if config.block_notifications { "true" } else { "false" };
    let dark_web = if config.force_dark_web || config.ext_dark_web { "true" } else { "false" };
    let ext_sponsor = if config.ext_sponsor_shield { "true" } else { "false" };
    let ext_cookie_silence = if config.ext_cookie_silence { "true" } else { "false" };
    let ext_clean_copy = if config.ext_clean_copy { "true" } else { "false" };
    let smooth_scroll = if config.smooth_scrolling { "true" } else { "false" };

    format!(
        r####"(function() {{
    const TAB_ID = {tab_id};
    const INITIAL_SCROLL_Y = {initial_scroll_y};
    const BLOCKED = {domains_json};
    const USERSCRIPTS = {userscripts_json};
    const SEND_DNT = {send_dnt};
    const SEND_GPC = {send_gpc};
    const WEBRTC_PROTECT = {webrtc_protect};
    const BLOCK_ALL_COOKIES = {block_all_cookies};
    const ANTI_FP = {anti_fp};
    const BLOCK_CAM = {block_cam};
    const BLOCK_MIC = {block_mic};
    const BLOCK_GEO = {block_geo};
    const BLOCK_NOTIF = {block_notif};
    const DARK_WEB = {dark_web};
    const EXT_SPONSOR = {ext_sponsor};
    const EXT_COOKIE_SILENCE = {ext_cookie_silence};
    const EXT_CLEAN_COPY = {ext_clean_copy};
    const SMOOTH_SCROLL = {smooth_scroll};

    function postIpc(payload) {{
        try {{
            if (window.ipc && window.ipc.postMessage) {{
                window.ipc.postMessage(JSON.stringify(payload));
            }}
        }} catch (_) {{}}
    }}

    if (SEND_DNT) {{
        try {{
            Object.defineProperty(Navigator.prototype, "doNotTrack", {{
                get: function() {{ return "1"; }},
                configurable: true
            }});
        }} catch (_) {{}}
    }}

    if (SEND_GPC) {{
        try {{
            Object.defineProperty(Navigator.prototype, "globalPrivacyControl", {{
                get: function() {{ return true; }},
                configurable: true
            }});
        }} catch (_) {{}}
    }}

    if (BLOCK_ALL_COOKIES) {{
        try {{
            Object.defineProperty(Document.prototype, "cookie", {{
                get: function() {{ return ""; }},
                set: function() {{ return ""; }},
                configurable: true
            }});
        }} catch (_) {{}}
    }}

    if (ANTI_FP) {{
        try {{
            Object.defineProperty(Navigator.prototype, "hardwareConcurrency", {{
                get: function() {{ return 8; }},
                configurable: true
            }});
            Object.defineProperty(Navigator.prototype, "deviceMemory", {{
                get: function() {{ return 8; }},
                configurable: true
            }});
            const origToDataURL = HTMLCanvasElement.prototype.toDataURL;
            HTMLCanvasElement.prototype.toDataURL = function() {{
                try {{
                    const ctx = this.getContext("2d");
                    if (ctx) {{
                        ctx.fillStyle = "rgba(1, 1, 1, 0.004)";
                        ctx.fillRect(0, 0, 1, 1);
                    }}
                }} catch (_) {{}}
                return origToDataURL.apply(this, arguments);
            }};
            if (window.WebGLRenderingContext) {{
                const origGetParam = WebGLRenderingContext.prototype.getParameter;
                WebGLRenderingContext.prototype.getParameter = function(p) {{
                    if (p === 37445) return "Generic GPU Vendor";
                    if (p === 37446) return "Generic WebGL Renderer";
                    return origGetParam.apply(this, arguments);
                }};
            }}
        }} catch (_) {{}}
    }}

    if (BLOCK_GEO && navigator.geolocation) {{
        try {{
            navigator.geolocation.getCurrentPosition = function(s, err) {{
                if (err) err({{ code: 1, message: "Geolocation blocked" }});
            }};
            navigator.geolocation.watchPosition = function(s, err) {{
                if (err) err({{ code: 1, message: "Geolocation blocked" }});
                return 0;
            }};
        }} catch (_) {{}}
    }}

    if ((BLOCK_CAM || BLOCK_MIC) && navigator.mediaDevices && navigator.mediaDevices.getUserMedia) {{
        const origGUM = navigator.mediaDevices.getUserMedia.bind(navigator.mediaDevices);
        navigator.mediaDevices.getUserMedia = function(constraints) {{
            if (constraints) {{
                if (BLOCK_CAM && constraints.video) return Promise.reject(new DOMException("Camera blocked", "NotAllowedError"));
                if (BLOCK_MIC && constraints.audio) return Promise.reject(new DOMException("Microphone blocked", "NotAllowedError"));
            }}
            return origGUM(constraints);
        }};
    }}

    if (BLOCK_NOTIF && window.Notification) {{
        try {{
            Object.defineProperty(Notification, "permission", {{
                get: function() {{ return "denied"; }},
                configurable: true
            }});
            Notification.requestPermission = function() {{
                return Promise.resolve("denied");
            }};
        }} catch (_) {{}}
    }}

    if (WEBRTC_PROTECT && window.RTCPeerConnection) {{
        const OrigPeerConnection = window.RTCPeerConnection;
        window.RTCPeerConnection = function(cfg, constraints) {{
            const safeCfg = Object.assign({{}}, cfg || {{}});
            safeCfg.iceTransportPolicy = "relay";
            return new OrigPeerConnection(safeCfg, constraints);
        }};
        window.RTCPeerConnection.prototype = OrigPeerConnection.prototype;
    }}

    function isHostBlocked(rawUrl) {{
        try {{
            const u = new URL(rawUrl, window.location.href);
            const h = (u.hostname || "").toLowerCase();
            if (!h) return false;
            for (let i = 0; i < BLOCKED.length; i++) {{
                const d = BLOCKED[i];
                if (h === d || h.endsWith("." + d)) return true;
            }}
        }} catch (_) {{}}
        return false;
    }}

    try {{
        Object.defineProperty(navigator, "sendBeacon", {{
            value: function() {{
                postIpc({{ cmd: "shield_blocked", tab_id: TAB_ID, count: 1 }});
                return true;
            }},
            writable: false,
            configurable: false
        }});
    }} catch (_) {{}}

    const origFetch = window.fetch;
    if (origFetch) {{
        window.fetch = function(input) {{
            try {{
                const urlStr = typeof input === "string" ? input : (input && input.url ? input.url : "");
                if (urlStr && isHostBlocked(urlStr)) {{
                    postIpc({{ cmd: "shield_blocked", tab_id: TAB_ID, count: 1 }});
                    return Promise.resolve(new Response("", {{ status: 204, statusText: "Blocked" }}));
                }}
            }} catch (_) {{}}
            return origFetch.apply(this, arguments);
        }};
    }}

    const origOpen = XMLHttpRequest.prototype.open;
    XMLHttpRequest.prototype.open = function(method, url) {{
        try {{
            if (url && isHostBlocked(String(url))) {{
                this.__onyx_blocked = true;
            }}
        }} catch (_) {{}}
        return origOpen.apply(this, arguments);
    }};

    const origSend = XMLHttpRequest.prototype.send;
    XMLHttpRequest.prototype.send = function() {{
        if (this.__onyx_blocked) {{
            postIpc({{ cmd: "shield_blocked", tab_id: TAB_ID, count: 1 }});
            return;
        }}
        return origSend.apply(this, arguments);
    }};

    function matchesDomain(pattern, host) {{
        if (!pattern || pattern === "*" || pattern === "<all_urls>") return true;
        const p = pattern.trim().toLowerCase().replace(/^\*\./, "");
        return host === p || host.endsWith("." + p);
    }}

    function injectStylesAndExtensions() {{
        if (window.location.href.startsWith("onyx://")) return;
        const host = (window.location.hostname || "").toLowerCase();

        if (!document.getElementById("__onyx_injected_style")) {{
            const style = document.createElement("style");
            style.id = "__onyx_injected_style";
            let css = `
                ::-webkit-scrollbar {{ width: 8px !important; height: 8px !important; background: #000000 !important; }}
                ::-webkit-scrollbar-track {{ background: #000000 !important; }}
                ::-webkit-scrollbar-thumb {{ background: #2c2c2e !important; border-radius: 4px !important; }}
                ::-webkit-scrollbar-thumb:hover {{ background: #48484a !important; }}
            `;

            if (SMOOTH_SCROLL) {{
                css += `html {{ scroll-behavior: smooth !important; }}`;
            }}

            if (DARK_WEB) {{
                css += `
                    :root, html {{
                        color-scheme: dark !important;
                        background-color: #000000 !important;
                    }}
                    body {{
                        background-color: #050507 !important;
                        color: #F5F5F7 !important;
                    }}
                `;
            }}

            if (EXT_COOKIE_SILENCE) {{
                css += `
                    [id*="cookie-banner"], [class*="cookie-banner"], [id*="cookie-consent"], [class*="cookie-consent"],
                    [id*="gdpr"], [class*="gdpr-banner"], #onetrust-consent-sdk, .cc-window, .fc-consent-root,
                    [aria-label*="cookie" i][role="dialog"] {{
                        display: none !important;
                        visibility: hidden !important;
                        opacity: 0 !important;
                        pointer-events: none !important;
                    }}
                `;
            }}

            if (EXT_CLEAN_COPY) {{
                css += `
                    *, *::before, *::after {{
                        user-select: text !important;
                        -webkit-user-select: text !important;
                    }}
                `;
            }}

            for (let i = 0; i < USERSCRIPTS.length; i++) {{
                const us = USERSCRIPTS[i];
                if (us && us.enabled && us.css_code && matchesDomain(us.domain_pattern, host)) {{
                    css += "\n" + us.css_code;
                }}
            }}

            style.textContent = css;
            (document.head || document.documentElement).appendChild(style);
        }}

        if (EXT_CLEAN_COPY) {{
            ["copy", "cut", "contextmenu", "selectstart", "dragstart"].forEach(function(ev) {{
                window.addEventListener(ev, function(e) {{ e.stopPropagation(); }}, true);
            }});
        }}

        if (EXT_SPONSOR) {{
            setInterval(function() {{
                const skipBtns = document.querySelectorAll(".ytp-ad-skip-button, .ytp-ad-skip-button-modern, .ytp-skip-ad-button");
                skipBtns.forEach(function(b) {{ try {{ b.click(); }} catch (_) {{}} }});
                const adShowing = document.querySelector(".ad-showing video");
                if (adShowing && !isNaN(adShowing.duration) && adShowing.duration > 0) {{
                    adShowing.currentTime = adShowing.duration;
                }}
            }}, 900);
        }}

        for (let i = 0; i < USERSCRIPTS.length; i++) {{
            const us = USERSCRIPTS[i];
            if (us && us.enabled && us.js_code && matchesDomain(us.domain_pattern, host)) {{
                try {{
                    const fn = new Function(us.js_code);
                    fn();
                }} catch (_) {{}}
            }}
        }}
    }}

    function installErrorOverlay(kind) {{
        try {{
            if (window.location.protocol === "about:") return;
            if (document.getElementById("__onyx_error")) return;
            const host = window.location.hostname || "";
            const offline = kind === "offline";
            const wrap = document.createElement("div");
            wrap.id = "__onyx_error";
            wrap.setAttribute("style", "position:fixed;inset:0;z-index:2147483647;background:#000000;display:flex;align-items:center;justify-content:center;padding:32px;box-sizing:border-box;font-family:-apple-system,BlinkMacSystemFont,'SF Pro Text','Inter','Segoe UI',sans-serif;");
            wrap.innerHTML =
                '<div style="max-width:560px;width:100%;color:#F5F5F7;">' +
                '<div style="font-size:23px;font-weight:600;letter-spacing:-0.01em;margin-bottom:10px;">' +
                (offline ? "Нет подключения к интернету" : "Время ожидания соединения истекло") +
                "</div>" +
                '<div style="font-size:13px;color:#86868B;line-height:1.5;margin-bottom:26px;">' +
                (offline ? "Браузер не может установить соединение с сетью." : "Сервер слишком долго не отвечает.") +
                (host ? ' Адрес: <span style="color:#F5F5F7;">' + host + "</span>." : "") +
                "</div>" +
                '<div style="font-size:14px;font-weight:600;margin-bottom:12px;">Как это исправить</div>' +
                '<div style="font-size:13px;color:#A1A1A6;line-height:1.6;margin-bottom:26px;">' +
                "<div style=\"margin-bottom:8px;\">Проверьте кабель, Wi-Fi или мобильный интернет.</div>" +
                "<div style=\"margin-bottom:8px;\">Если сеть защищена экраном или прокси-сервером, убедитесь, что Onyx имеет доступ.</div>" +
                "<div>Возможно, сайт временно недоступен — повторите попытку позже.</div>" +
                "</div>" +
                '<button id="__onyx_retry" style="height:34px;padding:0 18px;border-radius:999px;border:1px solid rgba(255,255,255,0.18);background:rgba(255,255,255,0.08);color:#F5F5F7;font-size:13px;font-weight:500;cursor:pointer;">Попробовать снова</button>' +
                "</div>";
            (document.body || document.documentElement).appendChild(wrap);
            const btn = document.getElementById("__onyx_retry");
            if (btn) {{
                btn.addEventListener("click", function() {{
                    try {{ window.location.reload(); }} catch (_) {{}}
                }});
            }}
        }} catch (_) {{}}
    }}

    function armErrorOverlay() {{
        if (!navigator.onLine) {{
            if (document.readyState === "loading") {{
                document.addEventListener("DOMContentLoaded", function() {{ installErrorOverlay("offline"); }});
            }} else {{
                installErrorOverlay("offline");
            }}
        }}
        window.addEventListener("offline", function() {{ installErrorOverlay("offline"); }});
    }}

    armErrorOverlay();

    if (document.documentElement) {{
        injectStylesAndExtensions();
    }}

    window.addEventListener("DOMContentLoaded", function() {{
        injectStylesAndExtensions();
        if (INITIAL_SCROLL_Y > 0) {{
            window.scrollTo(0, INITIAL_SCROLL_Y);
            setTimeout(function() {{ window.scrollTo(0, INITIAL_SCROLL_Y); }}, 120);
        }}
        postIpc({{
            cmd: "page_meta",
            tab_id: TAB_ID,
            title: document.title || window.location.hostname || window.location.href,
            url: window.location.href
        }});
    }});

    window.addEventListener("load", function() {{
        postIpc({{
            cmd: "page_meta",
            tab_id: TAB_ID,
            title: document.title || window.location.hostname || window.location.href,
            url: window.location.href
        }});
    }});

    let scrollTimer = null;
    window.addEventListener("scroll", function() {{
        if (scrollTimer) clearTimeout(scrollTimer);
        scrollTimer = setTimeout(function() {{
            postIpc({{
                cmd: "scroll_pos",
                tab_id: TAB_ID,
                scroll_y: window.scrollY || 0
            }});
        }}, 200);
    }}, {{ passive: true }});

    function sendKey(action, count) {{
        const payload = {{ cmd: "hotkey", action: action }};
        if (typeof count === "number") payload.count = count;
        postIpc(payload);
    }}

    window.addEventListener("keydown", function(e) {{
        const k = (e.key || "").toLowerCase();

        if (e.key === "F11") {{
            e.preventDefault();
            sendKey("toggle_zen");
            return;
        }}
        if (e.key === "F5") {{
            e.preventDefault();
            sendKey(e.shiftKey || e.ctrlKey ? "reload_hard" : "reload");
            return;
        }}
        if (e.key === "F6") {{
            e.preventDefault();
            sendKey("focus_url");
            return;
        }}
        if (e.key === "Escape") {{
            sendKey("escape");
            return;
        }}
        if (e.altKey && !e.ctrlKey) {{
            if (e.key === "ArrowLeft") {{
                e.preventDefault();
                sendKey("back");
                return;
            }}
            if (e.key === "ArrowRight") {{
                e.preventDefault();
                sendKey("forward");
                return;
            }}
            if (k === "d") {{
                e.preventDefault();
                sendKey("focus_url");
                return;
            }}
        }}

        if (!e.ctrlKey || e.altKey || e.metaKey) return;

        if (e.key === "Tab") {{
            e.preventDefault();
            sendKey(e.shiftKey ? "prev_tab" : "next_tab");
            return;
        }}
        if (e.key === ",") {{
            e.preventDefault();
            sendKey("open_settings");
            return;
        }}
        if (e.code === "Space") {{
            e.preventDefault();
            sendKey("spotlight");
            return;
        }}
        if (e.key === "+" || e.key === "=" || e.code === "NumpadAdd") {{
            e.preventDefault();
            sendKey("zoom_in");
            return;
        }}
        if (e.key === "-" || e.code === "NumpadSubtract") {{
            e.preventDefault();
            sendKey("zoom_out");
            return;
        }}
        if (e.key === "0" || e.code === "Numpad0") {{
            e.preventDefault();
            sendKey("zoom_reset");
            return;
        }}
        if (/^[1-9]$/.test(e.key)) {{
            e.preventDefault();
            sendKey("tab_index", parseInt(e.key, 10));
            return;
        }}

        switch (k) {{
            case "t":
                e.preventDefault();
                sendKey(e.shiftKey ? "reopen_tab" : "new_tab");
                break;
            case "w":
                e.preventDefault();
                sendKey("close_tab");
                break;
            case "F4":
                break;
            case "l":
                e.preventDefault();
                sendKey("focus_url");
                break;
            case "k":
                e.preventDefault();
                sendKey("spotlight");
                break;
            case "r":
                e.preventDefault();
                sendKey(e.shiftKey ? "reload_hard" : "reload");
                break;
            case "h":
                e.preventDefault();
                sendKey("open_history");
                break;
            case "j":
                e.preventDefault();
                sendKey("open_downloads");
                break;
            case "f":
                if (e.shiftKey) {{
                    e.preventDefault();
                    sendKey("toggle_zen");
                }}
                break;
            case "m":
                if (e.shiftKey) {{
                    e.preventDefault();
                    sendKey("trim_ram");
                }}
                break;
            default:
                break;
        }}
    }});

    window.addEventListener("keydown", function(e) {{
        if (e.ctrlKey && e.key === "F4") {{
            e.preventDefault();
            sendKey("close_tab");
        }}
    }});

    window.addEventListener("mousedown", function(e) {{
        if (e.button === 3) {{
            e.preventDefault();
            sendKey("back");
        }} else if (e.button === 4) {{
            e.preventDefault();
            sendKey("forward");
        }}
    }});

    window.addEventListener("wheel", function(e) {{
        if (!e.ctrlKey) return;
        e.preventDefault();
        sendKey(e.deltaY < 0 ? "zoom_in" : "zoom_out");
    }}, {{ passive: false }});

    let mouseTimer = null;
    window.addEventListener("mousemove", function(e) {{
        if (mouseTimer) return;
        mouseTimer = setTimeout(function() {{
            mouseTimer = null;
            postIpc({{ cmd: "mouse_y", scroll_y: e.clientY }});
        }}, 120);
    }}, {{ passive: true }});

    (function trackLocation() {{
        let lastUrl = "";
        let lastTitle = "";
        function report() {{
            const url = window.location.href;
            const title = document.title || window.location.hostname || url;
            if (url === lastUrl && title === lastTitle) return;
            lastUrl = url;
            lastTitle = title;
            postIpc({{ cmd: "page_meta", tab_id: TAB_ID, title: title, url: url }});
        }}
        try {{
            const push = history.pushState;
            history.pushState = function() {{
                const result = push.apply(this, arguments);
                setTimeout(report, 30);
                return result;
            }};
            const replace = history.replaceState;
            history.replaceState = function() {{
                const result = replace.apply(this, arguments);
                setTimeout(report, 30);
                return result;
            }};
        }} catch (_) {{}}
        window.addEventListener("popstate", function() {{ setTimeout(report, 30); }});
        window.addEventListener("hashchange", function() {{ setTimeout(report, 30); }});
        setInterval(report, 1200);
        window.addEventListener("load", report);
    }})();
}})();"####,
        tab_id = tab_id,
        initial_scroll_y = initial_scroll_y,
        domains_json = domains_json,
        userscripts_json = userscripts_json,
        send_dnt = send_dnt,
        send_gpc = send_gpc,
        webrtc_protect = webrtc_protect,
        block_all_cookies = block_all_cookies,
        anti_fp = anti_fp,
        block_cam = block_cam,
        block_mic = block_mic,
        block_geo = block_geo,
        block_notif = block_notif,
        dark_web = dark_web,
        ext_sponsor = ext_sponsor,
        ext_cookie_silence = ext_cookie_silence,
        ext_clean_copy = ext_clean_copy,
        smooth_scroll = smooth_scroll,
    )
}
