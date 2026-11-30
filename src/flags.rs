use crate::config::AppConfig;

pub fn build_chromium_flags(config: &AppConfig) -> String {
    let v8_mb = config.v8_max_old_space_mb.clamp(64, 4096);
    let proc_limit = config.renderer_process_limit.clamp(1, 32);

    let mut flags = vec![
        "--disable-background-networking".to_string(),
        "--disable-background-timer-throttling".to_string(),
        "--disable-breakpad".to_string(),
        "--disable-client-side-phishing-detection".to_string(),
        "--disable-component-update".to_string(),
        "--disable-default-apps".to_string(),
        "--disable-domain-reliability".to_string(),
        "--disable-ipc-flooding-protection".to_string(),
        "--disable-popup-blocking".to_string(),
        "--disable-prompt-on-repost".to_string(),
        "--disable-sync".to_string(),
        "--disable-translate".to_string(),
        "--metrics-recording-only".to_string(),
        "--no-first-run".to_string(),
        "--no-default-browser-check".to_string(),
        "--no-pings".to_string(),
        "--process-per-site".to_string(),
        format!("--renderer-process-limit={}", proc_limit),
        format!("--js-flags=--max-old-space-size={}", v8_mb),
    ];

    match config.proxy_mode.as_str() {
        "none" => {
            flags.push("--no-proxy-server".to_string());
        }
        "manual" => {
            let host = config.proxy_host.trim();
            if !host.is_empty() && config.proxy_port > 0 {
                let scheme = match config.proxy_type.as_str() {
                    "https" => "https",
                    "socks5" => "socks5",
                    _ => "http",
                };
                flags.push(format!(
                    "--proxy-server={}://{}:{}",
                    scheme, host, config.proxy_port
                ));
                let bypass = config.proxy_bypass_rules.trim();
                if !bypass.is_empty() {
                    let clean_bypass = bypass.replace(',', ";").replace(' ', "");
                    flags.push(format!("--proxy-bypass-list={}", clean_bypass));
                }
            }
        }
        _ => {}
    }

    if config.quic_enabled {
        flags.push("--enable-quic".to_string());
    } else {
        flags.push("--disable-quic".to_string());
    }

    if config.disable_ipv6 {
        flags.push("--disable-ipv6".to_string());
    }

    let mut host_rules = Vec::new();
    for line in config.custom_hosts_rules.lines() {
        let t = line.trim();
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        let parts: Vec<&str> = t.split_whitespace().collect();
        if parts.len() >= 2 {
            let ip = parts[0];
            let host = parts[1];
            host_rules.push(format!("MAP {} {}", host, ip));
        }
    }
    if !host_rules.is_empty() {
        flags.push(format!("--host-resolver-rules={}", host_rules.join(",")));
    }

    if !config.unpacked_extension_paths.is_empty() {
        let joined = config.unpacked_extension_paths.join(",");
        flags.push(format!("--load-extension={}", joined));
    }

    if !config.dns_prefetch_enabled && !config.page_preload {
        flags.push("--dns-prefetch-disable".to_string());
    }

    if config.smooth_scrolling {
        flags.push("--enable-smooth-scrolling".to_string());
    } else {
        flags.push("--disable-smooth-scrolling".to_string());
    }

    if config.webrtc_leak_protection {
        flags.push(
            "--force-webrtc-ip-handling-policy=disable_non_proxied_udp".to_string(),
        );
        flags.push("--enforce-webrtc-ip-permission-check".to_string());
    }

    if !config.hardware_acceleration {
        flags.push("--disable-gpu".to_string());
        flags.push("--disable-gpu-compositing".to_string());
    } else {
        flags.push("--enable-gpu-rasterization".to_string());
        flags.push("--enable-zero-copy".to_string());
    }

    flags.push("--disk-cache-size=268435456".to_string());
    flags.push("--enable-features=BackForwardCache,ParallelDownloading".to_string());

    let mut disabled_features = vec![
        "OptimizationHints".to_string(),
        "MediaRouter".to_string(),
        "Translate".to_string(),
        "AutofillServerCommunication".to_string(),
        "InterestFeedContentSuggestions".to_string(),
        "CertificateTransparencyComponentUpdater".to_string(),
        "HardwareMediaKeyHandling".to_string(),
        "CalculateNativeWinOcclusion".to_string(),
    ];

    flags.push("--disable-backgrounding-occluded-windows".to_string());

    if !config.dns_prefetch_enabled && !config.page_preload {
        disabled_features.push("OmniboxTriggerForNoStatePrefetch".to_string());
        disabled_features.push("NetworkPrediction".to_string());
    }

    if !config.doh_enabled {
        disabled_features.push("DnsOverHttps".to_string());
    }

    flags.push(format!(
        "--disable-features={}",
        disabled_features.join(",")
    ));

    if config.doh_enabled {
        let template = config.resolved_doh_template();
        flags.push("--enable-features=DnsOverHttps".to_string());
        flags.push("--dns-over-https-mode=secure".to_string());
        flags.push(format!("--dns-over-https-templates={}", template));
    }

    if config.cookie_policy == "block_third_party" {
        flags.push("--test-third-party-cookie-phaseout".to_string());
    }

    flags.join(" ")
}

pub fn apply_environment_flags(config: &AppConfig) {
    let args = build_chromium_flags(config);
    std::env::set_var("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS", args);
}
