use crate::config::AppConfig;

pub const UI_I18N: &[(&str, &str)] = &[
    ("Назад", "Back"),
    ("Вперед", "Forward"),
    ("Обновить", "Reload"),
    ("Домашняя страница", "Home page"),
    ("Защита от трекеров", "Tracker protection"),
    ("Поисковая система", "Search engine"),
    ("Расширения", "Extensions"),
    ("Открыть папку загрузок", "Open downloads folder"),
    ("Настройки", "Settings"),
    ("Свернуть", "Minimize"),
    ("Развернуть", "Maximize"),
    ("Закрыть", "Close"),
    ("Закрыть вкладку", "Close tab"),
    ("Новая вкладка", "New tab"),
    ("Введите веб-адрес или поисковый запрос", "Enter a web address or search query"),
    ("Вкладка", "Tab"),
    ("История", "History"),
    ("Перейти", "Open"),
    ("Действие", "Action"),
    ("Избранное", "Bookmarks"),
    ("Поиск", "Search"),
    ("Журнал", "History"),
    ("Очистить журнал", "Clear history"),
    ("Нет посещенных страниц", "No visited pages"),
    ("Меню", "Menu"),
    ("О браузере", "About"),
    ("О браузере и Обновления", "About and Updates"),
    ("Текущая версия", "Current version"),
    ("Состояние обновления", "Update status"),
    ("Автоматически устанавливать обновления в фоне", "Install updates automatically in background"),
    ("Проверка и установка", "Check and install"),
    ("Проверить сейчас", "Check now"),
    ("Перезапустить и обновить", "Restart and update"),
    ("Проверка обновлений...", "Checking for updates..."),
    ("Автоматический Picture-in-Picture при смене вкладки", "Automatic Picture-in-Picture on tab switch"),
    ("Режим чтения (Alt+R)", "Reader mode (Alt+R)"),
    ("Перевести страницу (Alt+T)", "Translate page (Alt+T)"),
    ("Профиль и Синхронизация", "Profile and Sync"),
    ("Вставить и перейти", "Paste and go"),
    ("Импорт из другого браузера", "Import from another browser"),
    ("Закладки и история", "Bookmarks and history"),
    ("Браузер по умолчанию", "Default browser"),
    ("Сделать Onyx браузером по умолчанию", "Make Onyx the default browser"),
    ("Персонализация", "Personalization"),
    ("Цвет акцента", "Accent color"),
    ("Название браузера", "Browser name"),
    ("Часы на стартовой", "Clock on start page"),
    ("Часы", "Clock"),
    ("Шрифт", "Font"),
    ("Системный", "System"),
    ("Малый", "Small"),
    ("Средний", "Medium"),
    ("Крупный", "Large"),
    ("Размер", "Size"),
    ("Формат", "Format"),
    ("24 часа", "24 hours"),
    ("12 часов", "12 hours"),
    ("Секунды", "Seconds"),
    ("Виджеты", "Widgets"),
    ("Ярлыки сайтов", "Site shortcuts"),
    ("Количество строк", "Row count"),
    ("Дополнительные настройки", "More settings"),
    ("Выбрать изображение", "Choose image"),
    ("Поиск или веб-адрес", "Search or web address"),
    ("Добавить в избранное", "Add to bookmarks"),
    ("Название", "Title"),
    ("Отмена", "Cancel"),
    ("Добавить", "Add"),
    ("Сохранено", "Saved"),
    ("Поиск по вкладкам, настройкам и сети", "Search tabs, settings and the web"),
    ("Перейти / Найти", "Go / Find"),
    ("Внешний вид и Интерфейс", "Appearance and Interface"),
    ("Поиск и навигация", "Search and navigation"),
    ("Сеть, Прокси и DNS", "Network, Proxy and DNS"),
    ("Приватность и Безопасность", "Privacy and Security"),
    ("Расширения и Модули", "Extensions and Modules"),
    ("Производительность и Система", "Performance and System"),
    ("Внешний вид", "Appearance"),
    ("Приватность и Защита", "Privacy"),
    ("Производительность", "Performance"),
    ("Язык интерфейса", "Interface language"),
    ("Фон новой вкладки", "New tab background"),
    ("Выбрать файл", "Choose file"),
    ("Убрать", "Remove"),
    ("Интенсивность стеклянного эффекта", "Glass effect intensity"),
    ("Компактная панель вкладок", "Compact tab bar"),
    ("Автоскрытие панели навигации (F11)", "Auto-hide navigation bar (F11)"),
    ("Темная тема для всех сайтов", "Dark theme for all sites"),
    ("Масштаб страниц по умолчанию", "Default page zoom"),
    ("Поисковая система", "Search engine"),
    ("Шаблон своего поиска (%s)", "Custom search template (%s)"),
    ("Поисковые подсказки", "Search suggestions"),
    ("Действие при запуске", "Startup action"),
    ("Домашняя страница", "Home page"),
    ("Восстановление вкладок сессии", "Restore session tabs"),
    ("Режим прокси", "Proxy mode"),
    ("Тип прокси", "Proxy type"),
    ("Хост и порт", "Host and port"),
    ("Логин и пароль", "Username and password"),
    ("Обход прокси", "Proxy bypass"),
    ("DNS поверх HTTPS (DoH)", "DNS over HTTPS (DoH)"),
    ("Провайдер DoH", "DoH provider"),
    ("Свой DoH URL", "Custom DoH URL"),
    ("Протокол QUIC / HTTP3", "QUIC / HTTP3 protocol"),
    ("Отключить IPv6", "Disable IPv6"),
    ("Защита от утечек через WebRTC", "WebRTC leak protection"),
    ("Упреждающее разрешение DNS", "DNS prefetching"),
    ("Правила hosts (IP домен)", "Hosts rules (IP domain)"),
    ("Принудительный HTTPS-Only", "Force HTTPS-Only"),
    ("Защита от цифрового отпечатка", "Fingerprint protection"),
    ("Удаление трекинговых параметров из URL", "Strip tracking parameters from URL"),
    ("Очистка хранилища при закрытии вкладки", "Clear storage on tab close"),
    ("Блокировка камеры", "Block camera"),
    ("Блокировка микрофона", "Block microphone"),
    ("Блокировка геолокации", "Block geolocation"),
    ("Блокировка уведомлений", "Block notifications"),
    ("User-Agent", "User-Agent"),
    ("Строка User-Agent", "User-Agent string"),
    ("Заголовки DNT и GPC", "DNT and GPC headers"),
    ("Политика Cookie", "Cookie policy"),
    ("Очистка кэша, Cookie и хранилища", "Clear cache, cookies and storage"),
    ("Очистить", "Clear"),
    ("Списки фильтрации", "Filter lists"),
    ("Обновить по сети", "Update online"),
    ("Подключить", "Add"),
    ("Удалить", "Delete"),
    ("Заблокированные домены, по одному в строке", "Blocked domains, one per line"),
    ("Onyx Dark Web", "Onyx Dark Web"),
    ("Ad & Sponsor Shield", "Ad & Sponsor Shield"),
    ("Cookie Silence", "Cookie Silence"),
    ("Clean Copy & Unblock", "Clean Copy & Unblock"),
    ("Перекрашивание светлых страниц в черную тему.", "Recolors light pages into a dark theme."),
    ("Пропуск рекламных вставок и интро на видео.", "Skips ad breaks and intros on video."),
    ("Скрытие баннеров согласия на Cookie.", "Hides cookie consent banners."),
    ("Снятие запрета на выделение и копирование.", "Removes selection and copy restrictions."),
    ("Распакованные расширения Chromium", "Unpacked Chromium extensions"),
    ("Подключить папку", "Add folder"),
    ("Отключить", "Disable"),
    ("UserScript & CSS Studio", "UserScript & CSS Studio"),
    ("Домен (* или example.com)", "Domain (* or example.com)"),
    ("JavaScript", "JavaScript"),
    ("CSS", "CSS"),
    ("Аппаратное ускорение GPU", "GPU hardware acceleration"),
    ("Автоматическая заморозка фоновых вкладок", "Automatic background tab freeze"),
    ("Плавная прокрутка страниц", "Smooth page scrolling"),
    ("Сетевая предзагрузка страниц", "Network page preload"),
    ("Папка для загрузок", "Downloads folder"),
    ("Открыть", "Open"),
    ("Выкл", "Off"),
    ("Через 15 мин", "After 15 min"),
    ("Через 1 час", "After 1 hour"),
    ("Стандартный", "Standard"),
    ("Глубокий (visionOS)", "Deep (visionOS)"),
    ("Выключено", "Off"),
    ("Перейти: ", "Go: "),
    ("Очистка кэша и Cookie", "Clear cache and cookies"),
    ("Данные", "Data"),
    ("Адрес", "Address"),
    ("Режим Дзен", "Zen mode"),
    ("Открыть Настройки", "Open Settings"),
    ("Открыть Расширения", "Open Extensions"),
    ("Открытый фон", "Custom background"),
];

const ICON_GOOGLE: &[u8] = include_bytes!("../assets/icon/google.jpg");
const ICON_YANDEX: &[u8] = include_bytes!("../assets/icon/yandex.png");
const ICON_DUCKDUCKGO: &[u8] = include_bytes!("../assets/icon/duckduckgo.jpg");
const ICON_BRAVE: &[u8] = include_bytes!("../assets/icon/brave-web-browser.jpg");
const ICON_BING: &[u8] = include_bytes!("../assets/icon/bing.jpg");

fn base64_encode(data: &[u8]) -> String {
    const TABLE: &[u8; 64] =
        b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = *chunk.get(1).unwrap_or(&0) as u32;
        let b2 = *chunk.get(2).unwrap_or(&0) as u32;
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((triple >> 18) & 63) as usize] as char);
        out.push(TABLE[((triple >> 12) & 63) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[((triple >> 6) & 63) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[(triple & 63) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

fn engine_images_json() -> String {
    static CACHE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    CACHE
        .get_or_init(|| {
            let mut map = serde_json::Map::new();
            map.insert(
                "google".to_string(),
                serde_json::Value::String(format!(
                    "data:image/jpeg;base64,{}",
                    base64_encode(ICON_GOOGLE)
                )),
            );
            map.insert(
                "yandex".to_string(),
                serde_json::Value::String(format!(
                    "data:image/png;base64,{}",
                    base64_encode(ICON_YANDEX)
                )),
            );
            map.insert(
                "duckduckgo".to_string(),
                serde_json::Value::String(format!(
                    "data:image/jpeg;base64,{}",
                    base64_encode(ICON_DUCKDUCKGO)
                )),
            );
            map.insert(
                "brave".to_string(),
                serde_json::Value::String(format!(
                    "data:image/jpeg;base64,{}",
                    base64_encode(ICON_BRAVE)
                )),
            );
            map.insert(
                "bing".to_string(),
                serde_json::Value::String(format!(
                    "data:image/jpeg;base64,{}",
                    base64_encode(ICON_BING)
                )),
            );
            serde_json::Value::Object(map).to_string()
        })
        .clone()
}

fn dict_json() -> String {
    let mut map = std::collections::HashMap::new();
    for (ru, en) in UI_I18N {
        map.insert(*ru, *en);
    }
    serde_json::to_string(&map).unwrap_or_else(|_| "{}".to_string())
}

pub fn build_shell_html(config: &AppConfig) -> String {
    let cfg_json = serde_json::to_string(config).unwrap_or_else(|_| "{}".to_string());
    let html = r####"<!DOCTYPE html>
<html lang="ru">
<head>
<meta charset="UTF-8">
<title>Onyx</title>
<style>
:root {
    --bg-black: #000000;
    --bg-deep: #08080A;
    --text-main: #F5F5F7;
    --text-muted: #86868B;
    --accent: #0A84FF;
    --lg-fill: linear-gradient(135deg, rgba(255, 255, 255, 0.10) 0%, rgba(255, 255, 255, 0.03) 45%, rgba(255, 255, 255, 0.01) 100%);
    --lg-fill-hover: linear-gradient(135deg, rgba(255, 255, 255, 0.16) 0%, rgba(255, 255, 255, 0.07) 45%, rgba(255, 255, 255, 0.03) 100%);
    --lg-blur: blur(32px) saturate(200%) brightness(1.1);
    --lg-border: rgba(255, 255, 255, 0.14);
    --lg-rim-top: rgba(255, 255, 255, 0.45);
    --lg-rim-top-hover: rgba(255, 255, 255, 0.65);
    --lg-ease: cubic-bezier(0.22, 1, 0.36, 1);
}
* {
    box-sizing: border-box;
    margin: 0;
    padding: 0;
    user-select: none;
    -webkit-tap-highlight-color: transparent;
    font-family: -apple-system, BlinkMacSystemFont, "SF Pro Text", "SF Pro Display", "Inter", "Segoe UI", sans-serif;
}
button, input, select, textarea {
    -webkit-appearance: none;
    appearance: none;
    -webkit-tap-highlight-color: transparent;
}
button:focus, button:focus-visible,
input:focus, input:focus-visible,
select:focus, select:focus-visible,
textarea:focus, textarea:focus-visible {
    outline: none;
}
::selection {
    background: rgba(255, 255, 255, 0.22);
    color: #FFFFFF;
}
html, body {
    width: 100%;
    height: 100%;
    overflow: hidden;
    background: #000000;
    color: var(--text-main);
    font-size: 13px;
    -webkit-font-smoothing: antialiased;
}
#shell {
    position: relative;
    display: flex;
    flex-direction: column;
    width: 100%;
    height: 86px;
    background: #000000;
}
body.compact #shell {
    height: 74px;
}
.lg-surface {
    background:
        linear-gradient(135deg, rgba(255, 255, 255, 0.09) 0%, rgba(255, 255, 255, 0.035) 45%, rgba(255, 255, 255, 0.012) 100%),
        rgba(19, 19, 22, 0.94);
    backdrop-filter: var(--lg-blur);
    -webkit-backdrop-filter: var(--lg-blur);
    border: 1px solid rgba(255, 255, 255, 0.13);
    box-shadow:
        inset 0 1px 0.5px rgba(255, 255, 255, 0.26),
        inset 0 -1px 1.5px 0 rgba(255, 255, 255, 0.07),
        0 14px 34px -6px rgba(0, 0, 0, 0.9);
    transition: background 0.24s var(--lg-ease), border-color 0.24s var(--lg-ease);
}
.lg-surface:hover {
    border-color: rgba(255, 255, 255, 0.18);
}
body[data-glass="off"] .lg-surface {
    background: #161618;
    backdrop-filter: none;
    -webkit-backdrop-filter: none;
    box-shadow: 0 0 0 1px rgba(255, 255, 255, 0.06), 0 8px 24px rgba(0, 0, 0, 0.55);
}
body[data-glass="off"] .lg-surface:hover {
    background: #1D1D20;
}
body[data-glass="standard"] .lg-surface {
    --lg-blur: blur(24px) saturate(180%);
}
body[data-glass="deep"] .lg-surface {
    --lg-blur: blur(40px) saturate(220%) brightness(1.14);
}
#workspace-dot {
    display: flex;
    align-items: center;
    gap: 6px;
    width: 9px;
    height: 22px;
    padding: 0;
    border: 1px solid transparent;
    border-radius: 999px;
    background: transparent;
    margin: 0 10px 0 6px;
    cursor: pointer;
    flex-shrink: 0;
    overflow: hidden;
    transition: width 0.26s cubic-bezier(0.22, 1, 0.36, 1), background 0.22s cubic-bezier(0.22, 1, 0.36, 1);
}
#workspace-dot::before {
    content: "";
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--ws-color, #0A84FF);
    box-shadow: 0 0 0 1px rgba(255, 255, 255, 0.18);
    flex-shrink: 0;
}
#workspace-dot:hover {
    width: auto;
    padding: 0 9px 0 7px;
    background: rgba(255, 255, 255, 0.06);
    border-color: rgba(255, 255, 255, 0.10);
}
#workspace-label {
    font-size: 11px;
    color: #F5F5F7;
    white-space: nowrap;
    opacity: 0;
    transition: opacity 0.18s ease;
}
#workspace-dot:hover #workspace-label {
    opacity: 1;
}
#island {
    display: none;
    align-items: center;
    gap: 8px;
    height: 30px;
    padding: 0 10px;
    margin: 0 8px;
    border-radius: 999px;
    background: linear-gradient(135deg, rgba(255, 255, 255, 0.14), rgba(255, 255, 255, 0.05));
    border: 1px solid rgba(255, 255, 255, 0.16);
    box-shadow: inset 0 1px 0.5px rgba(255, 255, 255, 0.4), 0 8px 22px -8px rgba(0, 0, 0, 0.9);
    overflow: hidden;
    flex-shrink: 0;
    transition: all 0.32s cubic-bezier(0.22, 1, 0.36, 1);
}
#island.visible {
    display: flex;
    animation: islandIn 0.32s cubic-bezier(0.22, 1, 0.36, 1);
}
#island.download {
    max-width: 260px;
}
@keyframes islandIn {
    from { opacity: 0; transform: scale(0.86); }
    to { opacity: 1; transform: scale(1); }
}
.island-eq {
    display: flex;
    align-items: flex-end;
    gap: 2px;
    height: 12px;
}
.island-eq span {
    width: 2px;
    background: #F5F5F7;
    border-radius: 2px;
    animation: eq 0.9s ease-in-out infinite;
}
.island-eq span:nth-child(1) { height: 5px; animation-delay: 0s; }
.island-eq span:nth-child(2) { height: 11px; animation-delay: 0.15s; }
.island-eq span:nth-child(3) { height: 7px; animation-delay: 0.3s; }
.island-eq span:nth-child(4) { height: 10px; animation-delay: 0.45s; }
@keyframes eq {
    0%, 100% { transform: scaleY(0.5); }
    50% { transform: scaleY(1); }
}
.island-title {
    font-size: 11.5px;
    color: #F5F5F7;
    max-width: 150px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
}
.island-actions {
    display: none;
    align-items: center;
    gap: 2px;
}
#island:hover .island-actions {
    display: flex;
}
.island-btn {
    width: 22px;
    height: 22px;
    border-radius: 999px;
    border: none;
    background: transparent;
    color: #F5F5F7;
    display: flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
}
.island-btn:hover {
    background: rgba(255, 255, 255, 0.14);
}
.island-btn svg {
    width: 12px;
    height: 12px;
    stroke: currentColor;
    fill: none;
    stroke-width: 1.6;
}
.island-download {
    display: none;
    align-items: center;
    gap: 8px;
}
#island.download .island-download {
    display: flex;
}
#island.download .island-eq,
#island.download .island-title,
#island.download .island-actions {
    display: none;
}
.island-ring {
    width: 13px;
    height: 13px;
    border-radius: 50%;
    border: 1.5px solid rgba(255, 255, 255, 0.22);
    border-top-color: #F5F5F7;
    animation: ring 0.9s linear infinite;
}
#island.done .island-ring {
    animation: none;
    border-color: #30D158;
}
@keyframes ring {
    to { transform: rotate(360deg); }
}
.island-dlname {
    font-size: 11.5px;
    color: #F5F5F7;
    max-width: 170px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
}
#tab-strip {
    display: flex;
    align-items: center;
    height: 44px;
    padding: 6px 10px 0 10px;
    overflow: hidden;
}
body.compact #workspace-dot {
    display: flex;
    align-items: center;
    gap: 6px;
    width: 9px;
    height: 22px;
    padding: 0;
    border: 1px solid transparent;
    border-radius: 999px;
    background: transparent;
    margin: 0 10px 0 6px;
    cursor: pointer;
    flex-shrink: 0;
    overflow: hidden;
    transition: width 0.26s cubic-bezier(0.22, 1, 0.36, 1), background 0.22s cubic-bezier(0.22, 1, 0.36, 1);
}
#workspace-dot::before {
    content: "";
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--ws-color, #0A84FF);
    box-shadow: 0 0 0 1px rgba(255, 255, 255, 0.18);
    flex-shrink: 0;
}
#workspace-dot:hover {
    width: auto;
    padding: 0 9px 0 7px;
    background: rgba(255, 255, 255, 0.06);
    border-color: rgba(255, 255, 255, 0.10);
}
#workspace-label {
    font-size: 11px;
    color: #F5F5F7;
    white-space: nowrap;
    opacity: 0;
    transition: opacity 0.18s ease;
}
#workspace-dot:hover #workspace-label {
    opacity: 1;
}
#island {
    display: none;
    align-items: center;
    gap: 8px;
    height: 30px;
    padding: 0 10px;
    margin: 0 8px;
    border-radius: 999px;
    background: linear-gradient(135deg, rgba(255, 255, 255, 0.14), rgba(255, 255, 255, 0.05));
    border: 1px solid rgba(255, 255, 255, 0.16);
    box-shadow: inset 0 1px 0.5px rgba(255, 255, 255, 0.4), 0 8px 22px -8px rgba(0, 0, 0, 0.9);
    overflow: hidden;
    flex-shrink: 0;
    transition: all 0.32s cubic-bezier(0.22, 1, 0.36, 1);
}
#island.visible {
    display: flex;
    animation: islandIn 0.32s cubic-bezier(0.22, 1, 0.36, 1);
}
#island.download {
    max-width: 260px;
}
@keyframes islandIn {
    from { opacity: 0; transform: scale(0.86); }
    to { opacity: 1; transform: scale(1); }
}
.island-eq {
    display: flex;
    align-items: flex-end;
    gap: 2px;
    height: 12px;
}
.island-eq span {
    width: 2px;
    background: #F5F5F7;
    border-radius: 2px;
    animation: eq 0.9s ease-in-out infinite;
}
.island-eq span:nth-child(1) { height: 5px; animation-delay: 0s; }
.island-eq span:nth-child(2) { height: 11px; animation-delay: 0.15s; }
.island-eq span:nth-child(3) { height: 7px; animation-delay: 0.3s; }
.island-eq span:nth-child(4) { height: 10px; animation-delay: 0.45s; }
@keyframes eq {
    0%, 100% { transform: scaleY(0.5); }
    50% { transform: scaleY(1); }
}
.island-title {
    font-size: 11.5px;
    color: #F5F5F7;
    max-width: 150px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
}
.island-actions {
    display: none;
    align-items: center;
    gap: 2px;
}
#island:hover .island-actions {
    display: flex;
}
.island-btn {
    width: 22px;
    height: 22px;
    border-radius: 999px;
    border: none;
    background: transparent;
    color: #F5F5F7;
    display: flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
}
.island-btn:hover {
    background: rgba(255, 255, 255, 0.14);
}
.island-btn svg {
    width: 12px;
    height: 12px;
    stroke: currentColor;
    fill: none;
    stroke-width: 1.6;
}
.island-download {
    display: none;
    align-items: center;
    gap: 8px;
}
#island.download .island-download {
    display: flex;
}
#island.download .island-eq,
#island.download .island-title,
#island.download .island-actions {
    display: none;
}
.island-ring {
    width: 13px;
    height: 13px;
    border-radius: 50%;
    border: 1.5px solid rgba(255, 255, 255, 0.22);
    border-top-color: #F5F5F7;
    animation: ring 0.9s linear infinite;
}
#island.done .island-ring {
    animation: none;
    border-color: #30D158;
}
@keyframes ring {
    to { transform: rotate(360deg); }
}
.island-dlname {
    font-size: 11.5px;
    color: #F5F5F7;
    max-width: 170px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
}
#tab-strip {
    height: 36px;
    padding-top: 4px;
}
#window-controls {
    display: flex;
    align-items: center;
    gap: 2px;
    margin-left: 8px;
    flex-shrink: 0;
    align-self: flex-start;
    margin-top: -1px;
}
.wc-btn {
    width: 38px;
    height: 28px;
    border: none;
    border-radius: 8px;
    background: transparent;
    color: var(--text-muted);
    display: flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    transition: background 0.18s var(--lg-ease), color 0.18s var(--lg-ease);
}
.wc-btn:hover {
    background: rgba(255, 255, 255, 0.09);
    color: var(--text-main);
}
.wc-btn:active {
    background: rgba(255, 255, 255, 0.14);
}
.wc-btn svg {
    width: 12px;
    height: 12px;
    stroke: currentColor;
    fill: none;
    stroke-width: 1.4;
}
.wc-close:hover {
    background: rgba(255, 69, 58, 0.20);
    color: #FF6961;
}
.wc-close:active {
    background: rgba(255, 69, 58, 0.32);
}
#tabs-list {
    display: flex;
    align-items: center;
    gap: 6px;
    overflow-x: auto;
    max-width: 100%;
    scrollbar-width: none;
}
#tabs-list::-webkit-scrollbar {
    display: none;
}
#tab-drag-spacer {
    flex: 1;
    height: 100%;
    min-width: 40px;
}
.tab-item {
    display: flex;
    align-items: center;
    gap: 9px;
    height: 34px;
    min-width: 160px;
    max-width: 268px;
    padding: 0 12px;
    border-radius: 999px;
    background: transparent;
    border: 1px solid transparent;
    color: var(--text-muted);
    cursor: pointer;
    flex-shrink: 0;
    transition: all 0.28s var(--lg-ease);
}
body.compact .tab-item {
    height: 28px;
    min-width: 140px;
}
.tab-item:hover {
    background: rgba(255, 255, 255, 0.07);
    border-color: rgba(255, 255, 255, 0.10);
    color: var(--text-main);
}
.tab-item.active {
    background: linear-gradient(135deg, rgba(255, 255, 255, 0.16) 0%, rgba(255, 255, 255, 0.06) 45%, rgba(255, 255, 255, 0.02) 100%);
    backdrop-filter: var(--lg-blur);
    -webkit-backdrop-filter: var(--lg-blur);
    border: 1px solid var(--lg-border);
    box-shadow:
        inset 0 1px 0.5px rgba(255, 255, 255, 0.4),
        inset 0 -1px 1px 0 rgba(255, 255, 255, 0.10),
        0 6px 18px -3px rgba(0, 0, 0, 0.8);
    color: var(--text-main);
}
.tab-item.active:hover {
    background: linear-gradient(135deg, rgba(255, 255, 255, 0.20) 0%, rgba(255, 255, 255, 0.09) 45%, rgba(255, 255, 255, 0.04) 100%);
    box-shadow:
        inset 0 1px 0.5px rgba(255, 255, 255, 0.6),
        inset 0 -1px 1px 0 rgba(255, 255, 255, 0.14),
        0 8px 22px -3px rgba(0, 0, 0, 0.85);
}
.tab-favicon {
    width: 14px;
    height: 14px;
    display: flex;
    align-items: center;
    justify-content: center;
    color: inherit;
    flex-shrink: 0;
}
.tab-favicon svg {
    width: 13px;
    height: 13px;
    stroke: currentColor;
    fill: none;
    stroke-width: 1.5;
}
.tab-favicon img {
    width: 13px;
    height: 13px;
    border-radius: 3px;
}
.tab-title {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 12.5px;
    font-weight: 400;
}
.tab-close {
    width: 18px;
    height: 18px;
    border-radius: 999px;
    border: none;
    background: transparent;
    color: inherit;
    display: flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    flex-shrink: 0;
    opacity: 0.6;
    transition: all 0.2s var(--lg-ease);
}
.tab-close:hover {
    background: rgba(255, 255, 255, 0.16);
    opacity: 1;
}
.tab-close svg {
    width: 10px;
    height: 10px;
    stroke: currentColor;
    fill: none;
    stroke-width: 1.8;
}
#btn-new-tab {
    width: 28px;
    height: 28px;
    border-radius: 999px;
    border: 1px solid transparent;
    background: transparent;
    color: var(--text-muted);
    display: flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    flex-shrink: 0;
    transition: all 0.28s var(--lg-ease);
}
#btn-new-tab:hover {
    background: rgba(255, 255, 255, 0.08);
    border-color: rgba(255, 255, 255, 0.12);
    color: var(--text-main);
}
#btn-new-tab svg {
    width: 15px;
    height: 15px;
    stroke: currentColor;
    fill: none;
    stroke-width: 1.6;
}
#nav-bar {
    display: flex;
    align-items: center;
    gap: 10px;
    height: 42px;
    padding: 0 10px;
    background: #000000;
}
body.compact #nav-bar {
    height: 38px;
}
.nav-group {
    display: flex;
    align-items: center;
    gap: 3px;
}
.icon-btn {
    width: 30px;
    height: 30px;
    border-radius: 999px;
    border: 1px solid transparent;
    background: transparent;
    color: var(--text-muted);
    display: flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    transition: background 0.24s var(--lg-ease), border-color 0.24s var(--lg-ease), color 0.24s var(--lg-ease), transform 0.16s var(--lg-ease);
}
.icon-btn:hover {
    background: rgba(255, 255, 255, 0.06);
    border-color: rgba(255, 255, 255, 0.09);
    color: var(--text-main);
}
.icon-btn:active {
    background: rgba(255, 255, 255, 0.10);
    transform: scale(0.96);
}
.icon-btn svg {
    width: 16px;
    height: 16px;
    stroke: currentColor;
    fill: none;
    stroke-width: 1.5;
}
#url-container {
    position: relative;
    flex: 1;
    display: flex;
    align-items: center;
}
#url-wrap {
    width: 100%;
    display: flex;
    align-items: center;
    height: 32px;
    border-radius: 999px;
    padding: 0 6px 0 8px;
    gap: 4px;
}
#url-wrap:focus-within {
    background: linear-gradient(135deg, rgba(255, 255, 255, 0.18) 0%, rgba(255, 255, 255, 0.08) 45%, rgba(255, 255, 255, 0.04) 100%);
    box-shadow:
        inset 0 1.5px 1px -0.5px rgba(255, 255, 255, 0.7),
        inset 0 -1px 2px 0 rgba(255, 255, 255, 0.16),
        0 14px 36px -4px rgba(0, 0, 0, 0.9);
}
.url-inside-btn {
    width: 24px;
    height: 24px;
    border-radius: 999px;
    border: none;
    background: transparent;
    color: var(--text-muted);
    display: flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    flex-shrink: 0;
    transition: all 0.24s var(--lg-ease);
}
.url-inside-btn:hover {
    background: rgba(255, 255, 255, 0.10);
    color: var(--text-main);
}
.url-inside-btn svg {
    width: 14px;
    height: 14px;
    stroke: currentColor;
    fill: none;
    stroke-width: 1.5;
}
#url-input {
    flex: 1;
    height: 100%;
    background: transparent;
    border: none;
    outline: none;
    color: var(--text-main);
    font-size: 13px;
    padding: 0 4px;
}
#url-input::placeholder {
    color: var(--text-muted);
}
#omnibox-panel {
    display: none;
}.omni-item {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    height: 34px;
    padding: 0 12px;
    border-radius: 14px;
    cursor: pointer;
    transition: background 0.18s var(--lg-ease);
}
.omni-item:hover {
    background: rgba(255, 255, 255, 0.10);
}
.omni-left {
    display: flex;
    align-items: center;
    gap: 10px;
    overflow: hidden;
}
.omni-left svg {
    width: 14px;
    height: 14px;
    stroke: var(--text-muted);
    fill: none;
    stroke-width: 1.5;
    flex-shrink: 0;
}
.omni-left img {
    width: 14px;
    height: 14px;
    border-radius: 3px;
    flex-shrink: 0;
}
.omni-text {
    color: var(--text-main);
    font-size: 13px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
}
.omni-tag {
    font-size: 11px;
    color: var(--text-muted);
    flex-shrink: 0;
}
#toast {
    position: fixed;
    right: 14px;
    top: 46px;
    border-radius: 999px;
    padding: 6px 14px;
    font-size: 12px;
    opacity: 0;
    pointer-events: none;
    transition: opacity 0.2s var(--lg-ease);
    z-index: 400;
}
#toast.visible {
    opacity: 1;
}
</style>
</head>
<body data-glass="deep">
<div id="shell">
    <div id="tab-strip">
        <button id="workspace-dot" title="Пространство"><span id="workspace-label">Личное</span></button>
        <div id="tabs-list"></div>
        <div id="tab-drag-spacer"></div>
        <div id="island">
            <div class="island-eq"><span></span><span></span><span></span><span></span></div>
            <span class="island-title"></span>
            <div class="island-actions">
                <button class="island-btn" data-media="toggle" title="Пауза / Плей"><svg viewBox="0 0 24 24"><path d="M8 5v14l11-7z"/></svg></button>
                <button class="island-btn" data-media="mute" title="Выключить звук"><svg viewBox="0 0 24 24"><path d="M11 5L6 9H3v6h3l5 4z"/><path d="M17 9l4 6M21 9l-4 6"/></svg></button>
                <button class="island-btn" data-media="goto" title="Перейти к вкладке"><svg viewBox="0 0 24 24"><path d="M9 18l6-6-6-6"/></svg></button>
            </div>
            <div class="island-download">
                <span class="island-ring"></span>
                <span class="island-dlname"></span>
                <button class="island-btn" id="island-open-download" title="Открыть файл"><svg viewBox="0 0 24 24"><path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/></svg></button>
            </div>
        </div>
        <div id="window-controls">
            <button class="wc-btn" id="wc-min" title="Свернуть">
                <svg viewBox="0 0 24 24"><path d="M5 12h14"/></svg>
            </button>
            <button class="wc-btn" id="wc-max" title="Развернуть">
                <svg viewBox="0 0 24 24"><rect x="5.5" y="5.5" width="13" height="13" rx="1.5"/></svg>
            </button>
            <button class="wc-btn wc-close" id="wc-close" title="Закрыть">
                <svg viewBox="0 0 24 24"><path d="M6 6l12 12M18 6L6 18"/></svg>
            </button>
        </div>
    </div>
    <div id="nav-bar">
        <div class="nav-group">
            <button class="icon-btn" id="btn-back" title="Назад">
                <svg viewBox="0 0 24 24"><path d="M15 18l-6-6 6-6"/></svg>
            </button>
            <button class="icon-btn" id="btn-forward" title="Вперед">
                <svg viewBox="0 0 24 24"><path d="M9 18l6-6-6-6"/></svg>
            </button>
            <button class="icon-btn" id="btn-reload" title="Обновить">
                <svg viewBox="0 0 24 24"><path d="M21 12a9 9 0 1 1-2.64-6.36"/><path d="M21 3v6h-6"/></svg>
            </button>
            <button class="icon-btn" id="btn-home" title="Домашняя страница">
                <svg viewBox="0 0 24 24"><path d="M3 10.5L12 3l9 7.5"/><path d="M5 9.5V20h14V9.5"/></svg>
            </button>
        </div>

        <div id="url-container">
            <div id="url-wrap" class="lg-surface">
                <button class="url-inside-btn" id="btn-shield-info" title="Защита от трекеров">
                    <svg viewBox="0 0 24 24"><path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/></svg>
                </button>
                <button class="url-inside-btn" id="btn-translate" title="Перевести страницу (Alt+T)">
                    <svg viewBox="0 0 24 24"><path d="M4 5h9M8.5 3v2M11 5c0 4-3 7-7 8"/><path d="M6 9c1.5 3 4 5 7 6"/><path d="M13 19l4-10 4 10"/><path d="M14.5 15.5h5"/></svg>
                </button>
                <button class="url-inside-btn" id="btn-reader" title="Режим чтения (Alt+R)">
                    <svg viewBox="0 0 24 24"><path d="M4 5h7a2 2 0 0 1 2 2v12a2 2 0 0 0-2-2H4z"/><path d="M20 5h-7a2 2 0 0 0-2 2v12a2 2 0 0 1 2-2h7z"/></svg>
                </button>
                <button class="url-inside-btn" id="btn-engine-cycle" title="Поисковая система">
                    <svg viewBox="0 0 24 24"><circle cx="11" cy="11" r="7"/><path d="M20 20l-3.8-3.8"/></svg>
                </button>
                <input id="url-input" type="text" spellcheck="false" autocomplete="off" placeholder="Введите веб-адрес или поисковый запрос" />
            </div>
        </div>

        <div class="nav-group">
            <button class="icon-btn" id="btn-extensions" title="Расширения">
                <svg viewBox="0 0 24 24"><path d="M19.439 7.85c-.049.322.059.648.289.878l1.568 1.568c.47.47.706 1.087.706 1.704s-.235 1.233-.706 1.704l-1.611 1.611a.98.98 0 0 1-.837.276c-.47-.07-.802-.48-.968-.925a2.501 2.501 0 1 0-3.214 3.214c.446.166.855.497.925.968a.979.979 0 0 1-.276.837l-1.61 1.61a2.404 2.404 0 0 1-1.705.707 2.402 2.402 0 0 1-1.704-.706l-1.568-1.568a1.026 1.026 0 0 0-.877-.29c-.493.074-.84.504-1.02.968a2.5 2.5 0 1 1-3.237-3.237c.464-.18.894-.527.967-1.02a1.026 1.026 0 0 0-.289-.877l-1.568-1.568A2.402 2.402 0 0 1 1.998 12c0-.617.236-1.234.706-1.704L4.23 8.77c.24-.24.581-.353.917-.303.515.077.877.528 1.073 1.01a2.5 2.5 0 1 0 3.259-3.259c-.482-.196-.933-.558-1.01-1.073-.05-.336.062-.676.303-.917l1.525-1.525A2.402 2.402 0 0 1 12 1.998c.617 0 1.234.236 1.704.706l1.568 1.568c.23.23.556.338.877.29.493-.074.84-.504 1.02-.968a2.5 2.5 0 1 1 3.237 3.237c-.464.18-.894.527-.967 1.02Z"/></svg>
            </button>
            <button class="icon-btn" id="btn-downloads" title="Открыть папку загрузок">
                <svg viewBox="0 0 24 24"><path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><path d="M7 10l5 5 5-5"/><path d="M12 15V3"/></svg>
            </button>
            <button class="icon-btn" id="btn-settings" title="Настройки">
                <svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"/></svg>
            </button>
            <button class="icon-btn" id="btn-menu" title="Меню">
                <svg viewBox="0 0 24 24"><path d="M4 7h16M4 12h16M4 17h16"/></svg>
            </button>
        </div>
    </div>
</div>
<div id="toast" class="lg-surface"></div>
<script>
let CURRENT_CFG = __INITIAL_CONFIG__;
const DICT = __DICT__;
const RUDICT = {};
Object.keys(DICT).forEach(function(k) { RUDICT[DICT[k]] = k; });

function translateDom() {
    const map = (CURRENT_CFG.language === "en") ? DICT : RUDICT;
    const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
    const nodes = [];
    while (walker.nextNode()) nodes.push(walker.currentNode);
    nodes.forEach(function(n) {
        const raw = n.nodeValue;
        if (!raw) return;
        const key = raw.trim();
        if (key && map[key]) {
            n.nodeValue = raw.replace(key, map[key]);
        }
    });
    document.querySelectorAll("[title],[placeholder]").forEach(function(el) {
        ["title", "placeholder"].forEach(function(attr) {
            const v = el.getAttribute(attr);
            if (v && map[v]) el.setAttribute(attr, map[v]);
        });
    });
}
let STATE = null;
let PANEL_COUNT = 0;

function sendCmd(payload) {
    try {
        if (window.ipc && window.ipc.postMessage) {
            window.ipc.postMessage(JSON.stringify(payload));
        }
    } catch (_) {}
}

function applyShellAppearance(cfg) {
    document.body.classList.toggle("compact", !!cfg.compact_tabs);
    document.body.setAttribute("data-glass", cfg.glass_intensity || "deep");
    const accent = cfg.accent_color || "#0A84FF";
    document.documentElement.style.setProperty("--accent", accent);
    document.documentElement.style.setProperty("--lg-accent", accent);
}

function getEngineName(code) {
    if (code === "google") return "Google";
    if (code === "yandex") return "Яндекс";
    if (code === "brave") return "Brave";
    if (code === "bing") return "Bing";
    if (code === "custom") return "Свой поиск";
    return "DuckDuckGo";
}

function getFaviconHtml(url) {
    if (!url || url.startsWith("onyx://home")) {
        return '<svg viewBox="0 0 24 24"><path d="M3 10.5L12 3l9 7.5"/><path d="M5 9.5V20h14V9.5"/></svg>';
    }
    if (url.startsWith("onyx://settings")) {
        return '<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="3"/><path d="M12 2v3M12 19v3M4.9 4.9l2.1 2.1M17 17l2.1 2.1M2 12h3M19 12h3M4.9 19.1L7 17M17 7l2.1-2.1"/></svg>';
    }
    if (url.startsWith("onyx://extensions")) {
        return '<svg viewBox="0 0 24 24"><rect x="4" y="4" width="16" height="16" rx="4"/><path d="M9 12h6M12 9v6"/></svg>';
    }
    try {
        const host = new URL(url).hostname;
        if (host) {
            return '<img src="https://icons.duckduckgo.com/ip3/' + encodeURIComponent(host) + '.ico" onerror="this.style.display=\'none\'" />';
        }
    } catch (_) {}
    return '<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="9"/><path d="M3.6 9h16.8M3.6 15h16.8"/></svg>';
}

function renderTabs(tabs, activeId) {
    const list = document.getElementById("tabs-list");
    list.innerHTML = "";
    (tabs || []).forEach(function(t) {
        const el = document.createElement("div");
        el.className = "tab-item" + (t.id === activeId ? " active" : "");
        el.title = t.title || t.url;

        const fav = document.createElement("span");
        fav.className = "tab-favicon";
        fav.innerHTML = getFaviconHtml(t.url);

        const title = document.createElement("span");
        title.className = "tab-title";
        title.textContent = t.title || t.url || "Новая вкладка";

        const close = document.createElement("button");
        close.className = "tab-close";
        close.title = "Закрыть вкладку";
        close.innerHTML = '<svg viewBox="0 0 24 24"><path d="M18 6L6 18M6 6l12 12"/></svg>';
        close.addEventListener("click", function(e) {
            e.stopPropagation();
            sendCmd({ cmd: "close_tab", tab_id: t.id });
        });

        el.appendChild(fav);
        el.appendChild(title);
        el.appendChild(close);
        el.addEventListener("click", function() {
            sendCmd({ cmd: "switch_tab", tab_id: t.id });
        });
        el.addEventListener("contextmenu", function(e) {
            e.preventDefault();
            sendCmd({ cmd: "freeze_tab", tab_id: t.id });
        });
        el.addEventListener("mousedown", function(e) {
            if (e.button === 1) {
                e.preventDefault();
                e.stopPropagation();
                sendCmd({ cmd: "close_tab", tab_id: t.id });
            }
        });
        list.appendChild(el);
    });

    const addBtn = document.createElement("button");
    addBtn.id = "btn-new-tab";
    addBtn.title = "Новая вкладка";
    addBtn.innerHTML = '<svg viewBox="0 0 24 24"><path d="M12 5v14M5 12h14"/></svg>';
    addBtn.addEventListener("click", function() {
        sendCmd({ cmd: "new_tab", url: "onyx://home" });
    });
    list.appendChild(addBtn);
}

let __shellSig = { value: "" };

window.__onyxUpdateShell = function(state) {
    STATE = state;
    if (state.config) {
        CURRENT_CFG = state.config;
        applyShellAppearance(CURRENT_CFG);
    }
    const sig = JSON.stringify(state.tabs) + "|" + state.active_id + "|" + (state.blocked_count || 0) +
        "|" + (state.media_playing ? state.media_title : "") +
        "|" + (state.download_active ? "1" : "0") + (state.download_done ? "1" : "0") +
        (state.download_name || "") + "|" + (state.workspace || 0);
    if (sig !== __shellSig.value) {
        __shellSig.value = sig;
        renderTabs(state.tabs, state.active_id);
        translateDom();
    }

    const urlInput = document.getElementById("url-input");
    if (document.activeElement !== urlInput) {
        urlInput.value = state.active_url === "onyx://home" ? "" : (state.active_url || "");
    }

    document.getElementById("btn-engine-cycle").title = "Поисковая система: " + getEngineName(CURRENT_CFG.search_engine);
    document.getElementById("btn-shield-info").title = "Заблокировано запросов: " + (state.blocked_count || 0);
    renderIsland(state);
    renderWorkspace(state.workspace || 0);
};

function renderWorkspace(index) {
    const dot = document.getElementById("workspace-dot");
    if (!dot) return;
    const colors = ["#0A84FF", "#BF5AF2", "#64D2FF"];
    const names = CURRENT_CFG.language === "en"
        ? ["Personal", "Work", "Private"]
        : ["Личное", "Работа", "Инкогнито+"];
    const idx = Math.min(Math.max(index, 0), 2);
    dot.style.setProperty("--ws-color", colors[idx]);
    dot.title = (CURRENT_CFG.language === "en" ? "Space: " : "Пространство: ") + names[idx];
    const label = document.getElementById("workspace-label");
    if (label) label.textContent = names[idx];
}

function renderIsland(state) {
    const island = document.getElementById("island");
    if (!island) return;
    const playing = !!state.media_playing;
    const downloading = !!state.download_active;
    const done = !!state.download_done;
    const titleEl = island.querySelector(".island-title");
    if (playing && !downloading) {
        island.classList.add("visible");
        island.classList.remove("download", "done");
        titleEl.textContent = state.media_title || "Воспроизведение";
    } else if (downloading || done) {
        island.classList.add("visible", "download");
        island.classList.toggle("done", done && !downloading);
        island.querySelector(".island-dlname").textContent = state.download_name || "Загрузка";
    } else {
        island.classList.remove("visible", "download", "done");
        titleEl.textContent = "";
    }
}

document.getElementById("btn-reader").addEventListener("click", function() {
    sendCmd({ cmd: "hotkey", action: "reader_toggle" });
});

document.getElementById("btn-translate").addEventListener("click", function() {
    sendCmd({ cmd: "hotkey", action: "translate" });
});

document.getElementById("workspace-dot").addEventListener("click", function() {
    const next = ((STATE && STATE.workspace) ? STATE.workspace + 1 : 1) % 3;
    sendCmd({ cmd: "workspace_switch", count: next });
});

document.querySelectorAll(".island-btn[data-media]").forEach(function(btn) {
    btn.addEventListener("click", function(e) {
        e.stopPropagation();
        const action = btn.getAttribute("data-media");
        if (action === "goto") sendCmd({ cmd: "island_goto" });
        else sendCmd({ cmd: "island_media", action: action });
    });
});

document.getElementById("island-open-download").addEventListener("click", function(e) {
    e.stopPropagation();
    sendCmd({ cmd: "island_open_download" });
});

window.__onyxFocusUrl = function() {
    const input = document.getElementById("url-input");
    input.focus();
    input.select();
};

window.__onyxBlurUrl = function() {
    const input = document.getElementById("url-input");
    if (input) input.blur();
    setPanel([]);
};

window.__onyxShowToast = function(text) {
    const t = document.getElementById("toast");
    t.textContent = text;
    t.classList.add("visible");
    if (window.__onyxToastTimer) clearTimeout(window.__onyxToastTimer);
    window.__onyxToastTimer = setTimeout(function() {
        t.classList.remove("visible");
    }, 2200);
};

function setPanel(items) {
    const list = (items || []).slice(0, 6).map(function(it) {
        return {
            label: it.label,
            tag: it.tag,
            kind: it.kind,
            target: it.target || "",
            tab_id: it.tab_id || 0
        };
    });
    const count = list.length;
    if (count === 0) {
        if (PANEL_COUNT !== 0) {
            PANEL_COUNT = 0;
            sendCmd({ cmd: "shell_dropdown", count: 0, items: [] });
        }
        return;
    }
    PANEL_COUNT = count;
    sendCmd({ cmd: "shell_dropdown", count: count, items: list });
}

let omniAbort = null;

function tr(text) {
    if (CURRENT_CFG.language === "en" && DICT[text]) return DICT[text];
    return text;
}

function matchScore(text, q) {
    if (!text) return 0;
    const t = String(text).toLowerCase();
    if (t.startsWith(q)) return 3;
    if (t.indexOf(" " + q) !== -1
        || t.indexOf("." + q) !== -1
        || t.indexOf("/" + q) !== -1
        || t.indexOf("-" + q) !== -1
        || t.indexOf("_" + q) !== -1) {
        return 2;
    }
    if (q.length >= 2 && t.indexOf(q) !== -1) return 1;
    return 0;
}

function hostOf(url) {
    try {
        return new URL(url).hostname;
    } catch (_) {
        return "";
    }
}

function collectLocalItems(query) {
    const q = query.trim().toLowerCase();
    const items = [];
    const seen = {};
    if (!q) return items;

    if (STATE && STATE.tabs) {
        STATE.tabs.forEach(function(t) {
            const score = Math.max(matchScore(t.title, q), matchScore(t.url, q), matchScore(hostOf(t.url), q));
            if (score > 0) {
                if (seen[t.url]) return;
                seen[t.url] = true;
                items.push({
                    label: tr(t.title || t.url),
                    tag: tr("Вкладка"),
                    kind: "tab",
                    target: t.url,
                    tab_id: t.id
                });
            }
        });
    }

    if (STATE && STATE.history) {
        STATE.history.forEach(function(h) {
            if (items.length >= 5) return;
            const score = Math.max(matchScore(h.title, q), matchScore(h.url, q), matchScore(hostOf(h.url), q));
            if (score > 0) {
                if (seen[h.url]) return;
                seen[h.url] = true;
                items.push({
                    label: tr(h.title || h.url),
                    tag: tr("История"),
                    kind: "url",
                    target: h.url
                });
            }
        });
    }

    const commands = [
        { keys: "настройки settings параметры", label: "Настройки", tag: "Перейти", url: "onyx://settings" },
        { keys: "расширения extensions модули", label: "Расширения", tag: "Перейти", url: "onyx://extensions" },
        { keys: "новая вкладка tab", label: "Новая вкладка", tag: "Действие", cmd: "new_tab_home" }
    ];
    commands.forEach(function(c) {
        const label = c.label.toLowerCase();
        let score = label.startsWith(q) ? 3 : 0;
        c.keys.split(/\s+/).forEach(function(k) {
            if (!k) return;
            if (k === q) score = Math.max(score, 3);
            else if (q.length >= 2 && k.indexOf(q) === 0) score = Math.max(score, 2);
        });
        if (score > 0) {
            items.push({
                label: tr(c.label),
                tag: tr(c.tag),
                kind: c.url ? "url" : "new_tab",
                target: c.url || ""
            });
        }
    });

    return items;
}

function updateOmniboxSuggestions(query) {
    const q = query.trim();
    if (!q) {
        setPanel([]);
        return;
    }

    setPanel(collectLocalItems(q));

    if (!CURRENT_CFG.search_suggestions || q.length < 2) {
        return;
    }
    if (omniAbort) {
        try { omniAbort.abort(); } catch (_) {}
    }
    omniAbort = new AbortController();
    fetch("https://duckduckgo.com/ac/?q=" + encodeURIComponent(q) + "&type=list", {
        signal: omniAbort.signal
    })
    .then(function(r) { return r.json(); })
    .then(function(data) {
        let phrases = [];
        if (Array.isArray(data) && Array.isArray(data[1])) phrases = data[1];
        else if (Array.isArray(data)) phrases = data.map(function(x) { return x.phrase || ""; }).filter(Boolean);

        const items = collectLocalItems(q);
        phrases.forEach(function(p) {
            if (items.length < 6 && p.toLowerCase() !== q.toLowerCase()) {
                items.push({
                    label: p,
                    tag: getEngineName(CURRENT_CFG.search_engine),
                    kind: "url",
                    target: p
                });
            }
        });
        if (document.activeElement === document.getElementById("url-input")) {
            setPanel(items);
        }
    })
    .catch(function() {});
}

document.getElementById("tab-strip").addEventListener("mousedown", function(e) {
    if (e.button === 0 && (e.target.id === "tab-strip" || e.target.id === "tab-drag-spacer" || e.target.id === "tabs-list")) {
        sendCmd({ cmd: "drag_window" });
    }
});


document.getElementById("wc-close").addEventListener("click", function() {
    sendCmd({ cmd: "window_control", action: "close" });
});
document.getElementById("wc-min").addEventListener("click", function() {
    sendCmd({ cmd: "window_control", action: "minimize" });
});
document.getElementById("wc-max").addEventListener("click", function() {
    sendCmd({ cmd: "window_control", action: "toggle_maximize" });
});

document.getElementById("btn-back").addEventListener("click", function() { sendCmd({ cmd: "nav_back" }); });
document.getElementById("btn-forward").addEventListener("click", function() { sendCmd({ cmd: "nav_forward" }); });
document.getElementById("btn-reload").addEventListener("click", function() { sendCmd({ cmd: "nav_reload" }); });
document.getElementById("btn-home").addEventListener("click", function() { sendCmd({ cmd: "navigate", url: "onyx://home" }); });
document.getElementById("btn-shield-info").addEventListener("click", function() {
    const cnt = STATE ? (STATE.blocked_count || 0) : 0;
    const mode = CURRENT_CFG.https_only_mode ? "HTTPS-Only" : "Стандартный режим";
    window.__onyxShowToast("Заблокировано запросов: " + cnt + " · " + mode);
});
document.getElementById("btn-engine-cycle").addEventListener("click", function() {
    const order = ["duckduckgo", "google", "yandex", "brave", "bing"];
    const cur = CURRENT_CFG.search_engine || "duckduckgo";
    const idx = order.indexOf(cur);
    const next = order[(idx + 1) % order.length];
    CURRENT_CFG.search_engine = next;
    sendCmd({ cmd: "set_search_engine", engine: next });
    window.__onyxShowToast("Поиск: " + getEngineName(next));
});
document.getElementById("btn-extensions").addEventListener("click", function() {
    sendCmd({ cmd: "navigate", url: "onyx://extensions" });
});
document.getElementById("btn-downloads").addEventListener("click", function() {
    sendCmd({ cmd: "open_downloads" });
});
document.getElementById("btn-settings").addEventListener("click", function() {
    sendCmd({ cmd: "navigate", url: "onyx://settings" });
});
document.getElementById("btn-menu").addEventListener("click", function(e) {
    e.stopPropagation();
    sendCmd({ cmd: "menu_toggle" });
});

const urlInputEl = document.getElementById("url-input");
urlInputEl.addEventListener("input", function() {
    updateOmniboxSuggestions(this.value);
});
urlInputEl.addEventListener("focus", function() {
    sendCmd({ cmd: "menu_close" });
    if (this.value.trim().length > 0) {
        updateOmniboxSuggestions(this.value);
    }
});
urlInputEl.addEventListener("blur", function() {
    setTimeout(function() { setPanel([]); }, 260);
});
urlInputEl.addEventListener("keydown", function(e) {
    if (e.key === "Enter") {
        e.preventDefault();
        const val = this.value.trim();
        setPanel([]);
        if (val) {
            sendCmd({ cmd: "navigate", url: val });
            this.blur();
        }
    } else if (e.key === "Escape") {
        setPanel([]);
        this.blur();
    }
});

window.addEventListener("keydown", function(e) {
    if (e.key === "Escape") {
        sendCmd({ cmd: "hotkey", action: "escape" });
        return;
    }
    if (e.key === "F11") {
        e.preventDefault();
        sendCmd({ cmd: "hotkey", action: "toggle_zen" });
        return;
    }
    if (e.ctrlKey && !e.altKey) {
        const k = e.key.toLowerCase();
        if (k === "t" && !e.shiftKey) {
            e.preventDefault();
            sendCmd({ cmd: "new_tab", url: "onyx://home" });
        } else if (k === "w" && !e.shiftKey) {
            e.preventDefault();
            sendCmd({ cmd: "close_tab" });
        } else if (k === "l" && !e.shiftKey) {
            e.preventDefault();
            window.__onyxFocusUrl();
        } else if ((k === "k" || e.code === "Space") && !e.shiftKey) {
            e.preventDefault();
            window.__onyxFocusUrl();
        } else if (e.key === "Tab") {
            e.preventDefault();
            sendCmd({ cmd: "hotkey", action: "next_tab" });
        } else if (e.shiftKey && k === "v") {
            e.preventDefault();
            sendCmd({ cmd: "paste_go" });
        } else if (e.key === ",") {
            e.preventDefault();
            sendCmd({ cmd: "navigate", url: "onyx://settings" });
        } else if (e.key === "Escape") {
            sendCmd({ cmd: "menu_close" });
        }
    }
});

applyShellAppearance(CURRENT_CFG);
translateDom();
sendCmd({ cmd: "shell_ready" });
</script>
</body>
</html>"####;

    html.replace("__INITIAL_CONFIG__", &cfg_json).replace("__DICT__", &dict_json())
}

pub fn build_internal_page_html(
    page_url: &str,
    config: &AppConfig,
    state_json: &str,
) -> String {
    let cfg_json = serde_json::to_string(config).unwrap_or_else(|_| "{}".to_string());
    let mode = if page_url.starts_with("onyx://history") {
        "history"
    } else if page_url.starts_with("onyx://extensions") {
        "extensions"
    } else if page_url.starts_with("onyx://settings")
        || page_url.starts_with("onyx://customize")
        || page_url.starts_with("onyx://memory")
    {
        "settings"
    } else {
        "home"
    };

    let template = r####"<!DOCTYPE html>
<html lang="ru">
<head>
<meta charset="UTF-8">
<title>Новая вкладка</title>
<style>
:root {
    --bg-black: #000000;
    --text-main: #F5F5F7;
    --text-muted: #86868B;
    --accent: #0A84FF;
    --lg-fill: linear-gradient(135deg, rgba(255, 255, 255, 0.10) 0%, rgba(255, 255, 255, 0.03) 45%, rgba(255, 255, 255, 0.01) 100%);
    --lg-fill-hover: linear-gradient(135deg, rgba(255, 255, 255, 0.16) 0%, rgba(255, 255, 255, 0.07) 45%, rgba(255, 255, 255, 0.03) 100%);
    --lg-blur: blur(32px) saturate(200%) brightness(1.1);
    --lg-border: rgba(255, 255, 255, 0.14);
    --lg-rim-top: rgba(255, 255, 255, 0.45);
    --lg-rim-top-hover: rgba(255, 255, 255, 0.65);
    --lg-ease: cubic-bezier(0.22, 1, 0.36, 1);
}
* {
    box-sizing: border-box;
    margin: 0;
    padding: 0;
    user-select: none;
    -webkit-tap-highlight-color: transparent;
    font-family: -apple-system, BlinkMacSystemFont, "SF Pro Text", "SF Pro Display", "Inter", "Segoe UI", sans-serif;
}
input, textarea {
    user-select: text;
}
button, input, select, textarea {
    -webkit-appearance: none;
    appearance: none;
    -webkit-tap-highlight-color: transparent;
}
button:focus, button:focus-visible,
input:focus, input:focus-visible,
select:focus, select:focus-visible,
textarea:focus, textarea:focus-visible {
    outline: none;
}
::selection {
    background: rgba(255, 255, 255, 0.22);
    color: #FFFFFF;
}
html, body {
    width: 100%;
    min-height: 100vh;
    background:
        radial-gradient(700px circle at 50% 12%, rgba(255, 255, 255, 0.028), transparent 72%),
        radial-gradient(520px circle at 84% 78%, rgba(255, 255, 255, 0.018), transparent 70%),
        #000000;
    color: var(--text-main);
    font-size: 13px;
    -webkit-font-smoothing: antialiased;
}
::-webkit-scrollbar {
    width: 6px;
    height: 6px;
    background: transparent;
}
::-webkit-scrollbar-track {
    background: transparent;
}
::-webkit-scrollbar-thumb {
    background: rgba(255, 255, 255, 0.18);
    border-radius: 999px;
}
::-webkit-scrollbar-thumb:hover {
    background: rgba(255, 255, 255, 0.30);
}
.lg-surface {
    background:
        linear-gradient(135deg, rgba(255, 255, 255, 0.09) 0%, rgba(255, 255, 255, 0.035) 45%, rgba(255, 255, 255, 0.012) 100%),
        rgba(19, 19, 22, 0.94);
    backdrop-filter: var(--lg-blur);
    -webkit-backdrop-filter: var(--lg-blur);
    border: 1px solid rgba(255, 255, 255, 0.13);
    box-shadow:
        inset 0 1px 0.5px rgba(255, 255, 255, 0.26),
        inset 0 -1px 1.5px 0 rgba(255, 255, 255, 0.07),
        0 14px 34px -6px rgba(0, 0, 0, 0.9);
    border-radius: 20px;
    transition: background 0.24s var(--lg-ease), border-color 0.24s var(--lg-ease);
}
.lg-surface:hover {
    border-color: rgba(255, 255, 255, 0.18);
}
body[data-glass="off"] .lg-surface {
    background: #161618;
    backdrop-filter: none;
    -webkit-backdrop-filter: none;
    box-shadow: 0 0 0 1px rgba(255, 255, 255, 0.06), 0 8px 24px rgba(0, 0, 0, 0.55);
}
body[data-glass="off"] .lg-surface:hover {
    background: #1D1D20;
}
body[data-glass="standard"] .lg-surface {
    --lg-blur: blur(24px) saturate(180%);
}
body[data-glass="deep"] .lg-surface {
    --lg-blur: blur(40px) saturate(220%) brightness(1.14);
}

#view-home {
    position: relative;
    z-index: 1;
    display: none;
    width: 100%;
    min-height: 100vh;
    padding: 21vh 24px 56px 24px;
}
#home-wallpaper {
    position: fixed;
    inset: 0;
    z-index: 0;
    background-repeat: no-repeat;
    background-size: cover;
    background-position: center;
    pointer-events: none;
}
#home-wallpaper::after {
    content: "";
    position: absolute;
    inset: 0;
    background: linear-gradient(180deg, rgba(0, 0, 0, 0.18) 0%, rgba(0, 0, 0, 0.45) 55%, rgba(0, 0, 0, 0.72) 100%);
}
.home-container {
    max-width: 660px;
    margin: 0 auto;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 30px;
}
.home-clock {
    font-size: 46px;
    font-weight: 300;
    letter-spacing: -0.02em;
    color: #3A3A40;
    margin-bottom: -2px;
    user-select: none;
    font-variant-numeric: tabular-nums;
}
.home-clock.font-serif {
    font-family: Georgia, "Times New Roman", serif;
    font-weight: 400;
}
.home-clock.font-mono {
    font-family: "SF Mono", "Cascadia Mono", "Consolas", monospace;
    font-weight: 300;
}
.home-widgets {
    display: flex;
    align-items: center;
    gap: 10px;
    margin-bottom: -6px;
}
.home-widget {
    padding: 6px 14px;
    border-radius: 999px;
    border: 1px solid rgba(255, 255, 255, 0.10);
    background: rgba(255, 255, 255, 0.035);
    color: #55555C;
    font-size: 12px;
    letter-spacing: 0.01em;
    user-select: none;
}
.search-wrapper {
    position: relative;
    width: 100%;
    max-width: 580px;
}
.search-box {
    width: 100%;
    height: 50px;
    border-radius: 999px;
    display: flex;
    align-items: center;
    padding: 0 18px;
    gap: 12px;
}
.search-box:focus-within {
    background: linear-gradient(135deg, rgba(255, 255, 255, 0.18) 0%, rgba(255, 255, 255, 0.08) 45%, rgba(255, 255, 255, 0.04) 100%);
    box-shadow:
        inset 0 1.5px 1px -0.5px rgba(255, 255, 255, 0.7),
        inset 0 -1px 2px 0 rgba(255, 255, 255, 0.16),
        0 14px 36px -4px rgba(0, 0, 0, 0.9);
}
.search-box svg {
    width: 17px;
    height: 17px;
    stroke: var(--text-muted);
    fill: none;
    stroke-width: 1.5;
    flex-shrink: 0;
}
.engine-badge {
    width: 24px;
    height: 24px;
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
}
.engine-badge svg {
    width: 22px;
    height: 22px;
    stroke: none;
    fill: none;
}
.engine-badge img {
    width: 22px;
    height: 22px;
    border-radius: 6px;
    object-fit: cover;
    display: block;
}
#home-search-input {
    flex: 1;
    height: 100%;
    background: transparent;
    border: none;
    outline: none;
    color: var(--text-main);
    font-size: 14px;
}
#home-search-input::placeholder {
    color: var(--text-muted);
}
.search-hint {
    font-size: 11px;
    color: var(--text-muted);
    padding: 3px 9px;
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.05);
    border: 1px solid rgba(255, 255, 255, 0.09);
    box-shadow: inset 0 1px 0.5px rgba(255, 255, 255, 0.25);
}
#suggestions-dropdown {
    position: absolute;
    top: 58px;
    left: 0;
    right: 0;
    border-radius: 20px;
    overflow: hidden;
    display: none;
    z-index: 40;
    padding: 6px;
}
.suggestion-item {
    padding: 0 12px;
    height: 34px;
    color: var(--text-main);
    font-size: 13px;
    cursor: pointer;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    border-radius: 14px;
    transition: background 0.18s var(--lg-ease);
}
.suggestion-item:hover {
    background: rgba(255, 255, 255, 0.10);
}
.suggestion-left {
    display: flex;
    align-items: center;
    gap: 10px;
    overflow: hidden;
}
.suggestion-left svg {
    width: 14px;
    height: 14px;
    stroke: var(--text-muted);
    fill: none;
    stroke-width: 1.5;
    flex-shrink: 0;
}
.suggestion-left span {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
}
.fav-badge {
    font-size: 11px;
    color: var(--text-muted);
    flex-shrink: 0;
}
.favorites-grid {
    width: 100%;
    max-width: 580px;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(96px, 1fr));
    gap: 16px;
}
.fav-item {
    position: relative;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 10px;
    padding: 12px 8px;
    border-radius: 20px;
    cursor: pointer;
    transition: transform 0.28s var(--lg-ease);
}
.fav-item:hover {
    transform: translateY(-3px);
}
.fav-icon {
    width: 56px;
    height: 56px;
    border-radius: 16px;
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 15px;
    font-weight: 500;
    color: var(--text-main);
    overflow: hidden;
}
.fav-icon img {
    width: 28px;
    height: 28px;
    border-radius: 7px;
    object-fit: contain;
}
.fav-icon svg {
    width: 21px;
    height: 21px;
    stroke: var(--text-muted);
    fill: none;
    stroke-width: 1.5;
}
.fav-title {
    font-size: 12px;
    color: var(--text-muted);
    max-width: 90px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    text-align: center;
    transition: color 0.2s var(--lg-ease);
}
.fav-item:hover .fav-title {
    color: var(--text-main);
}
.fav-remove {
    position: absolute;
    top: 4px;
    right: 10px;
    width: 20px;
    height: 20px;
    border-radius: 999px;
    border: 1px solid var(--lg-border);
    background: rgba(20, 20, 24, 0.85);
    color: var(--text-muted);
    display: none;
    align-items: center;
    justify-content: center;
    cursor: pointer;
}
.fav-item:hover .fav-remove {
    display: flex;
}
.fav-remove:hover {
    background: rgba(255, 255, 255, 0.14);
    color: var(--text-main);
}
.fav-remove svg {
    width: 10px;
    height: 10px;
    stroke: currentColor;
    fill: none;
    stroke-width: 1.8;
}

#view-history {
    display: none;
    width: 100%;
    min-height: 100vh;
    padding: 32px 24px 56px 24px;
}
.history-wrap {
    max-width: 760px;
    margin: 0 auto;
    display: flex;
    flex-direction: column;
    gap: 16px;
}
.history-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
}
.history-list {
    padding: 8px 10px;
    display: flex;
    flex-direction: column;
}
.history-row {
    display: flex;
    align-items: center;
    gap: 12px;
    min-height: 46px;
    padding: 6px 8px;
    border-radius: 12px;
    cursor: pointer;
    transition: background 0.18s cubic-bezier(0.22, 1, 0.36, 1);
}
.history-row:hover {
    background: rgba(255, 255, 255, 0.07);
}
.history-row + .history-row {
    border-top: 1px solid rgba(255, 255, 255, 0.05);
}
.history-fav {
    width: 18px;
    height: 18px;
    border-radius: 5px;
    flex-shrink: 0;
    display: flex;
    align-items: center;
    justify-content: center;
}
.history-fav img {
    width: 16px;
    height: 16px;
    border-radius: 4px;
}
.history-fav svg {
    width: 14px;
    height: 14px;
    stroke: var(--text-muted);
    fill: none;
    stroke-width: 1.5;
}
.history-main {
    display: flex;
    flex-direction: column;
    gap: 2px;
    overflow: hidden;
}
.history-title {
    font-size: 13px;
    color: var(--text-main);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
}
.history-url {
    font-size: 11px;
    color: var(--text-muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
}
.history-empty {
    padding: 22px 12px;
    text-align: center;
    font-size: 13px;
    color: var(--text-muted);
}

#personalize-fab {
    position: fixed;
    right: 22px;
    bottom: 22px;
    width: 46px;
    height: 46px;
    border-radius: 50%;
    border: 1px solid rgba(255, 255, 255, 0.14);
    background: linear-gradient(135deg, rgba(255, 255, 255, 0.10), rgba(255, 255, 255, 0.03));
    backdrop-filter: blur(24px) saturate(180%);
    -webkit-backdrop-filter: blur(24px) saturate(180%);
    box-shadow: inset 0 1px 0.5px rgba(255, 255, 255, 0.30), 0 12px 28px -8px rgba(0, 0, 0, 0.9);
    color: #F5F5F7;
    display: none;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    z-index: 90;
    transition: transform 0.18s cubic-bezier(0.22, 1, 0.36, 1), background 0.24s cubic-bezier(0.22, 1, 0.36, 1);
}
#personalize-fab:hover {
    background: rgba(255, 255, 255, 0.13);
    transform: translateY(-1px);
}
#personalize-fab:active {
    transform: scale(0.95);
}
#personalize-fab svg {
    width: 20px;
    height: 20px;
    stroke: currentColor;
    fill: none;
    stroke-width: 1.5;
}
#personalize-panel {
    position: fixed;
    right: 20px;
    bottom: 80px;
    width: 322px;
    max-height: calc(100vh - 130px);
    overflow-y: auto;
    border-radius: 20px;
    background:
        linear-gradient(135deg, rgba(255, 255, 255, 0.08) 0%, rgba(255, 255, 255, 0.03) 45%, rgba(255, 255, 255, 0.012) 100%),
        rgba(22, 22, 26, 0.97);
    border: 1px solid rgba(255, 255, 255, 0.14);
    box-shadow: inset 0 1px 0.5px rgba(255, 255, 255, 0.26), 0 20px 44px -10px rgba(0, 0, 0, 0.95);
    padding: 16px;
    display: none;
    flex-direction: column;
    gap: 14px;
    z-index: 95;
}
#personalize-panel.open {
    display: flex;
    animation: panelIn 0.22s cubic-bezier(0.22, 1, 0.36, 1);
}
@keyframes panelIn {
    from { opacity: 0; transform: translateY(8px); }
    to { opacity: 1; transform: translateY(0); }
}
.p-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
}
.p-title {
    font-size: 14px;
    font-weight: 600;
    color: var(--text-main);
}
.p-close {
    width: 26px;
    height: 26px;
    border-radius: 50%;
    border: none;
    background: transparent;
    color: var(--text-muted);
    display: flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
}
.p-close:hover {
    background: rgba(255, 255, 255, 0.08);
    color: var(--text-main);
}
.p-close svg {
    width: 13px;
    height: 13px;
    stroke: currentColor;
    fill: none;
    stroke-width: 1.6;
}
.p-label {
    font-size: 12px;
    color: var(--text-muted);
}
.swatches {
    display: flex;
    gap: 10px;
    flex-wrap: wrap;
}
.swatch {
    width: 30px;
    height: 30px;
    border-radius: 50%;
    cursor: pointer;
    border: 2px solid transparent;
    box-shadow: inset 0 1px 0.5px rgba(255, 255, 255, 0.4);
    transition: border-color 0.18s cubic-bezier(0.22, 1, 0.36, 1), transform 0.18s cubic-bezier(0.22, 1, 0.36, 1);
}
.swatch:hover {
    transform: scale(1.06);
}
.swatch.active {
    border-color: #F5F5F7;
}
.p-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    min-height: 34px;
    gap: 12px;
}
.p-actions {
    display: flex;
    gap: 8px;
}
.p-link {
    display: flex;
    align-items: center;
    justify-content: space-between;
    height: 36px;
    padding: 0 12px;
    border-radius: 10px;
    background: rgba(255, 255, 255, 0.05);
    border: 1px solid rgba(255, 255, 255, 0.10);
    color: var(--text-main);
    font-size: 12px;
    cursor: pointer;
    transition: background 0.2s cubic-bezier(0.22, 1, 0.36, 1);
}
.p-link:hover {
    background: rgba(255, 255, 255, 0.10);
}
.p-link svg {
    width: 14px;
    height: 14px;
    stroke: var(--text-muted);
    fill: none;
    stroke-width: 1.5;
}

.modal-backdrop {
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.6);
    backdrop-filter: blur(10px);
    -webkit-backdrop-filter: blur(10px);
    display: none;
    align-items: center;
    justify-content: center;
    z-index: 120;
}
.modal-backdrop.open {
    display: flex;
}
.modal-card {
    width: 100%;
    max-width: 400px;
    padding: 22px;
    display: flex;
    flex-direction: column;
    gap: 14px;
}
.modal-title {
    font-size: 15px;
    font-weight: 600;
    color: var(--text-main);
}
.modal-actions {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    margin-top: 2px;
}

#spotlight-backdrop {
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.5);
    backdrop-filter: blur(12px);
    -webkit-backdrop-filter: blur(12px);
    display: none;
    align-items: flex-start;
    justify-content: center;
    padding-top: 14vh;
    z-index: 200;
}
#spotlight-backdrop.open {
    display: flex;
}
.spotlight-card {
    width: 100%;
    max-width: 560px;
    border-radius: 22px;
    overflow: hidden;
}
.spotlight-input-row {
    display: flex;
    align-items: center;
    height: 54px;
    padding: 0 18px;
    gap: 12px;
    border-bottom: 1px solid rgba(255, 255, 255, 0.08);
}
.spotlight-input-row svg {
    width: 18px;
    height: 18px;
    stroke: var(--text-muted);
    fill: none;
    stroke-width: 1.5;
}
#spotlight-input {
    flex: 1;
    height: 100%;
    background: transparent;
    border: none;
    outline: none;
    color: var(--text-main);
    font-size: 15px;
}
#spotlight-list {
    max-height: 320px;
    overflow-y: auto;
    padding: 6px;
}
.spot-item {
    display: flex;
    align-items: center;
    justify-content: space-between;
    height: 36px;
    padding: 0 12px;
    border-radius: 14px;
    cursor: pointer;
    transition: background 0.18s var(--lg-ease);
}
.spot-item:hover {
    background: rgba(255, 255, 255, 0.10);
}
.spot-title {
    font-size: 13px;
    color: var(--text-main);
}
.spot-badge {
    font-size: 11px;
    color: var(--text-muted);
}

#view-settings {
    display: none;
    width: 100%;
    min-height: 100vh;
}
.settings-layout {
    display: flex;
    min-height: 100vh;
}
.settings-sidebar {
    width: 250px;
    padding: 22px 12px;
    display: flex;
    flex-direction: column;
    gap: 4px;
    flex-shrink: 0;
    border-right: 1px solid rgba(255, 255, 255, 0.07);
    background: rgba(255, 255, 255, 0.015);
}
.sidebar-header {
    font-size: 15px;
    font-weight: 600;
    color: var(--text-main);
    padding: 0 12px 14px 12px;
}
.nav-tab {
    display: flex;
    align-items: center;
    gap: 10px;
    height: 38px;
    padding: 0 12px;
    border-radius: 999px;
    border: 1px solid transparent;
    background: transparent;
    color: var(--text-muted);
    font-size: 13px;
    font-weight: 500;
    cursor: pointer;
    text-align: left;
    transition: background 0.24s var(--lg-ease), border-color 0.24s var(--lg-ease), color 0.24s var(--lg-ease);
}
.nav-tab:hover {
    background: rgba(255, 255, 255, 0.06);
    color: var(--text-main);
}
.nav-tab.active {
    background: linear-gradient(135deg, rgba(255, 255, 255, 0.16) 0%, rgba(255, 255, 255, 0.06) 45%, rgba(255, 255, 255, 0.03) 100%);
    backdrop-filter: var(--lg-blur);
    -webkit-backdrop-filter: var(--lg-blur);
    border: 1px solid rgba(255, 255, 255, 0.14);
    box-shadow:
        inset 0 1px 0.5px rgba(255, 255, 255, 0.28),
        inset 0 -1px 1px 0 rgba(255, 255, 255, 0.07),
        0 6px 18px -4px rgba(0, 0, 0, 0.8);
    color: var(--text-main);
}
.nav-tab.active:hover {
    background: linear-gradient(135deg, rgba(255, 255, 255, 0.20) 0%, rgba(255, 255, 255, 0.09) 45%, rgba(255, 255, 255, 0.04) 100%);
    box-shadow:
        inset 0 1px 0.5px rgba(255, 255, 255, 0.40),
        inset 0 -1px 1px 0 rgba(255, 255, 255, 0.10),
        0 8px 22px -4px rgba(0, 0, 0, 0.85);
}
.nav-tab svg {
    width: 16px;
    height: 16px;
    stroke: currentColor;
    fill: none;
    stroke-width: 1.5;
    flex-shrink: 0;
}
.settings-content {
    flex: 1;
    padding: 28px 44px 64px 44px;
    max-width: 880px;
}
.settings-section {
    display: none;
    flex-direction: column;
    gap: 18px;
}
.settings-section.active {
    display: flex;
}
.section-title {
    font-size: 20px;
    font-weight: 600;
    color: var(--text-main);
    letter-spacing: -0.01em;
}
.card-group {
    padding: 8px 18px;
    display: flex;
    flex-direction: column;
}
.setting-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    min-height: 44px;
    padding: 4px 0;
    gap: 18px;
}
.setting-row + .setting-row {
    border-top: 1px solid rgba(255, 255, 255, 0.06);
}
.setting-label {
    font-size: 13px;
    font-weight: 400;
    color: var(--text-main);
}
.setting-value {
    font-size: 12px;
    color: var(--text-muted);
    text-align: right;
}
.input-text, .select-box, .textarea-box {
    background: linear-gradient(135deg, rgba(255, 255, 255, 0.08) 0%, rgba(255, 255, 255, 0.02) 100%);
    border: 1px solid rgba(255, 255, 255, 0.12);
    box-shadow:
        inset 0 1px 0.5px rgba(255, 255, 255, 0.28),
        0 4px 14px -4px rgba(0, 0, 0, 0.7);
    border-radius: 999px;
    color: var(--text-main);
    font-size: 12px;
    height: 32px;
    padding: 0 14px;
    outline: none;
    transition: all 0.28s var(--lg-ease);
}
.input-text:hover, .select-box:hover, .textarea-box:hover {
    background: linear-gradient(135deg, rgba(255, 255, 255, 0.12) 0%, rgba(255, 255, 255, 0.04) 100%);
    border-color: rgba(255, 255, 255, 0.18);
}
.input-text:focus, .select-box:focus, .textarea-box:focus {
    background: linear-gradient(135deg, rgba(255, 255, 255, 0.16) 0%, rgba(255, 255, 255, 0.06) 100%);
    border-color: rgba(255, 255, 255, 0.24);
    box-shadow:
        inset 0 1.5px 1px -0.5px rgba(255, 255, 255, 0.55),
        0 8px 22px -6px rgba(0, 0, 0, 0.8);
}
.select-box {
    min-width: 210px;
    cursor: pointer;
}
select.select-box option {
    background: #141416;
    color: #F5F5F7;
}
.textarea-box {
    width: 100%;
    min-height: 70px;
    padding: 10px 14px;
    border-radius: 16px;
    resize: vertical;
}
.switch {
    position: relative;
    display: inline-block;
    width: 40px;
    height: 23px;
    flex-shrink: 0;
}
.switch input {
    opacity: 0;
    width: 0;
    height: 0;
}
.slider {
    position: absolute;
    cursor: pointer;
    inset: 0;
    background-color: rgba(255, 255, 255, 0.12);
    border: 1px solid rgba(255, 255, 255, 0.10);
    box-shadow: inset 0 1px 2px rgba(0, 0, 0, 0.5);
    border-radius: 999px;
    transition: all 0.28s var(--lg-ease);
}
.slider:before {
    position: absolute;
    content: "";
    height: 17px;
    width: 17px;
    left: 2px;
    bottom: 2px;
    background: linear-gradient(180deg, #FFFFFF, #E2E2E6);
    border-radius: 50%;
    box-shadow: 0 1px 3px rgba(0, 0, 0, 0.6);
    transition: all 0.28s var(--lg-ease);
}
.switch input:checked + .slider {
    background: linear-gradient(135deg, #2E9BFF, #0A84FF);
    border-color: rgba(120, 190, 255, 0.5);
    box-shadow: inset 0 1px 1px rgba(255, 255, 255, 0.35);
}
.switch input:checked + .slider:before {
    transform: translateX(17px);
}
.btn {
    height: 32px;
    padding: 0 15px;
    border-radius: 999px;
    border: 1px solid rgba(255, 255, 255, 0.12);
    background: rgba(255, 255, 255, 0.06);
    color: var(--text-main);
    font-size: 12px;
    font-weight: 500;
    cursor: pointer;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    transition: background 0.24s var(--lg-ease), border-color 0.24s var(--lg-ease), transform 0.16s var(--lg-ease);
}
.btn:hover {
    background: rgba(255, 255, 255, 0.11);
    border-color: rgba(255, 255, 255, 0.16);
}
.btn:active {
    background: rgba(255, 255, 255, 0.15);
    transform: scale(0.97);
}
button, .nav-tab, .row, .p-link, .swatch, .fav-item, .ext-card {
    user-select: none;
}
.btn-primary {
    background: linear-gradient(180deg, #FFFFFF, #E8E8EC);
    color: #000000;
    border-color: rgba(255, 255, 255, 0.5);
    box-shadow:
        inset 0 1px 0.5px rgba(255, 255, 255, 0.9),
        0 8px 22px -8px rgba(255, 255, 255, 0.35);
}
.btn-primary:hover {
    background: linear-gradient(180deg, #FFFFFF, #F2F2F5);
}
.ext-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(250px, 1fr));
    gap: 16px;
}
.ext-card {
    padding: 18px;
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    gap: 16px;
}
.ext-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
}
.ext-icon {
    width: 36px;
    height: 36px;
    border-radius: 12px;
    background: linear-gradient(135deg, rgba(255, 255, 255, 0.14), rgba(255, 255, 255, 0.03));
    border: 1px solid rgba(255, 255, 255, 0.12);
    box-shadow: inset 0 1px 0.5px rgba(255, 255, 255, 0.35);
    display: flex;
    align-items: center;
    justify-content: center;
}
.ext-icon svg {
    width: 18px;
    height: 18px;
    stroke: var(--text-main);
    fill: none;
    stroke-width: 1.5;
}
.ext-title {
    font-size: 14px;
    font-weight: 600;
    color: var(--text-main);
}
.ext-desc {
    font-size: 12px;
    color: var(--text-muted);
    line-height: 1.45;
    margin-top: 4px;
}
.sub-list {
    display: flex;
    flex-direction: column;
    gap: 6px;
}
#save-pill {
    position: fixed;
    bottom: 22px;
    right: 26px;
    border-radius: 999px;
    padding: 7px 16px;
    font-size: 12px;
    opacity: 0;
    pointer-events: none;
    transition: opacity 0.2s var(--lg-ease);
    z-index: 150;
}
#save-pill.visible {
    opacity: 1;
}
</style>
</head>
<body data-glass="deep">

<div id="home-wallpaper"></div>

<div id="view-home">
    <div class="home-container">
        <div class="home-clock" id="home-clock">00:00</div>
        <div class="home-widgets" id="home-widgets">
            <div class="home-widget" id="home-date"></div>
        </div>
        <div class="search-wrapper">
            <div class="search-box lg-surface">
                <span class="engine-badge" id="engine-badge"></span>
                <input id="home-search-input" type="text" autocomplete="off" spellcheck="false" placeholder="Поиск или веб-адрес" />
                <span class="search-hint">Ctrl+K</span>
            </div>
            <div id="suggestions-dropdown" class="lg-surface"></div>
        </div>

        <div class="favorites-grid" id="favorites-grid"></div>
    </div>
</div>

<button id="personalize-fab" title="Персонализация">
    <svg viewBox="0 0 24 24"><path d="M12 3a9 9 0 1 0 0 18h1.5a2.5 2.5 0 0 0 0-5H13a1.5 1.5 0 0 1 0-3h4a4 4 0 0 0 0-8z"/><circle cx="7.5" cy="10.5" r="1"/><circle cx="10" cy="7" r="1"/><circle cx="14" cy="7" r="1"/></svg>
</button>

<div id="personalize-panel">
    <div class="p-head">
        <span class="p-title">Персонализация</span>
        <button class="p-close" id="personalize-close">
            <svg viewBox="0 0 24 24"><path d="M18 6L6 18M6 6l12 12"/></svg>
        </button>
    </div>

    <span class="p-label">Цвет акцента</span>
    <div class="swatches" id="accent-swatches"></div>

    <span class="p-label">Фон новой вкладки</span>
    <div class="p-actions">
        <button class="p-link" id="p-wallpaper-pick" style="flex:1;">
            <span>Выбрать изображение</span>
        </button>
        <button class="p-link" id="p-wallpaper-clear" style="flex:0 0 96px; justify-content:center;">
            <span>Убрать</span>
        </button>
    </div>

    <div class="p-row">
        <span class="p-label">Название браузера</span>
        <label class="switch"><input id="p-show-brand" type="checkbox" /><span class="slider"></span></label>
    </div>
    <div class="p-row">
        <span class="p-label">Ярлыки сайтов</span>
        <label class="switch"><input id="p-show-tiles" type="checkbox" /><span class="slider"></span></label>
    </div>
    <span class="p-label">Часы</span>
    <div class="p-row">
        <span class="p-label">Шрифт</span>
        <select id="p-clock-font" class="select-box" style="min-width:120px;">
            <option value="sans">Системный</option>
            <option value="serif">Serif</option>
            <option value="mono">Monospace</option>
        </select>
    </div>
    <div class="p-row">
        <span class="p-label">Размер</span>
        <select id="p-clock-size" class="select-box" style="min-width:120px;">
            <option value="36">Малый</option>
            <option value="46">Средний</option>
            <option value="58">Крупный</option>
        </select>
    </div>
    <div class="p-row">
        <span class="p-label">Формат</span>
        <select id="p-clock-format" class="select-box" style="min-width:120px;">
            <option value="24">24 часа</option>
            <option value="12">12 часов</option>
        </select>
    </div>
    <div class="p-row">
        <span class="p-label">Секунды</span>
        <label class="switch"><input id="p-clock-seconds" type="checkbox" /><span class="slider"></span></label>
    </div>
    <div class="p-row">
        <span class="p-label">Виджеты</span>
        <label class="switch"><input id="p-widgets" type="checkbox" /><span class="slider"></span></label>
    </div>
    <div class="p-row">
        <span class="p-label">Количество строк</span>
        <select id="p-tiles-rows" class="select-box" style="min-width:92px;">
            <option value="1">1</option>
            <option value="2">2</option>
            <option value="3">3</option>
        </select>
    </div>

    <button class="p-link" id="p-open-settings">
        <span>Дополнительные настройки</span>
        <svg viewBox="0 0 24 24"><path d="M9 18l6-6-6-6"/></svg>
    </button>
</div>

<div id="view-history">
    <div class="history-wrap">
        <div class="history-head">
            <h1 class="section-title">Журнал</h1>
            <button class="btn" id="btn-clear-history">Очистить журнал</button>
        </div>
        <div id="history-list" class="history-list lg-surface"></div>
    </div>
</div>

<div class="modal-backdrop" id="modal-add-site">
    <div class="modal-card lg-surface">
        <div class="modal-title">Добавить в избранное</div>
        <input id="modal-site-title" class="input-text" style="width:100%;" type="text" placeholder="Название" />
        <input id="modal-site-url" class="input-text" style="width:100%;" type="text" placeholder="https://github.com" />
        <div class="modal-actions">
            <button class="btn" id="btn-modal-cancel">Отмена</button>
            <button class="btn btn-primary" id="btn-modal-save">Добавить</button>
        </div>
    </div>
</div>

<div id="spotlight-backdrop">
    <div class="spotlight-card lg-surface">
        <div class="spotlight-input-row">
            <svg viewBox="0 0 24 24"><circle cx="11" cy="11" r="7"/><path d="M20 20l-3.8-3.8"/></svg>
            <input id="spotlight-input" type="text" autocomplete="off" spellcheck="false" placeholder="Поиск по вкладкам, настройкам и сети" />
        </div>
        <div id="spotlight-list"></div>
    </div>
</div>

<div id="view-settings">
    <div class="settings-layout">
        <aside class="settings-sidebar">
            <div class="sidebar-header">Настройки</div>
            <button class="nav-tab active" data-sec="sec-appearance">
                <svg viewBox="0 0 24 24"><rect x="3" y="3" width="18" height="18" rx="5"/><path d="M3 9h18"/></svg>
                <span>Внешний вид</span>
            </button>
            <button class="nav-tab" data-sec="sec-search">
                <svg viewBox="0 0 24 24"><circle cx="11" cy="11" r="7"/><path d="M20 20l-3.8-3.8"/></svg>
                <span>Поиск и навигация</span>
            </button>
            <button class="nav-tab" data-sec="sec-network">
                <svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="9"/><path d="M3.6 9h16.8M3.6 15h16.8"/><path d="M12 3a14 14 0 0 1 0 18M12 3a14 14 0 0 0 0 18"/></svg>
                <span>Сеть, Прокси и DNS</span>
            </button>
            <button class="nav-tab" data-sec="sec-privacy">
                <svg viewBox="0 0 24 24"><path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/></svg>
                <span>Приватность и Защита</span>
            </button>
            <button class="nav-tab" data-sec="sec-extensions">
                <svg viewBox="0 0 24 24"><rect x="4" y="4" width="16" height="16" rx="5"/><path d="M9 12h6M12 9v6"/></svg>
                <span>Расширения</span>
            </button>
            <button class="nav-tab" data-sec="sec-system">
                <svg viewBox="0 0 24 24"><rect x="4" y="4" width="16" height="16" rx="4"/><path d="M9 1.8v2.2M15 1.8v2.2M9 20v2.2M15 20v2.2M20 9h2.2M20 15h2.2M1.8 9H4M1.8 15H4"/></svg>
                <span>Производительность</span>
            </button>
            <button class="nav-tab" data-sec="sec-profile">
                <svg viewBox="0 0 24 24"><circle cx="12" cy="8" r="4"/><path d="M4 21c0-4 3.6-6.5 8-6.5s8 2.5 8 6.5"/></svg>
                <span>Профиль и Синхронизация</span>
            </button>
            <button class="nav-tab" data-sec="sec-about">
                <svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="9"/><path d="M12 11v6"/><path d="M12 7.5v.5"/></svg>
                <span>О браузере</span>
            </button>
        </aside>

        <main class="settings-content">
            <section class="settings-section active" id="sec-appearance">
                <h1 class="section-title">Внешний вид и Интерфейс</h1>
                <div class="card-group lg-surface">
                    <div class="setting-row">
                        <span class="setting-label">Язык интерфейса</span>
                        <select id="cfg-language" class="select-box auto-save">
                            <option value="ru">Русский</option>
                            <option value="en">English</option>
                        </select>
                    </div>
                    <div class="setting-row">
                        <span class="setting-label">Фон новой вкладки</span>
                        <div style="display:flex; gap:8px; align-items:center;">
                            <span id="wallpaper-name" style="font-size:12px; color:var(--text-muted); max-width:170px; overflow:hidden; text-overflow:ellipsis; white-space:nowrap;"></span>
                            <button class="btn" id="btn-pick-wallpaper">Выбрать файл</button>
                            <button class="btn" id="btn-clear-wallpaper">Убрать</button>
                        </div>
                    </div>
                    <div class="setting-row">
                        <span class="setting-label">Интенсивность стеклянного эффекта</span>
                        <select id="cfg-glass-intensity" class="select-box auto-save">
                            <option value="off">Выключено</option>
                            <option value="standard">Стандартный</option>
                            <option value="deep">Глубокий (visionOS)</option>
                        </select>
                    </div>
                    <div class="setting-row">
                        <span class="setting-label">Компактная панель вкладок</span>
                        <label class="switch"><input id="cfg-compact-tabs" class="auto-save" type="checkbox" /><span class="slider"></span></label>
                    </div>
                    <div class="setting-row">
                        <span class="setting-label">Автоскрытие панели навигации (F11)</span>
                        <label class="switch"><input id="cfg-zen-mode" class="auto-save" type="checkbox" /><span class="slider"></span></label>
                    </div>
                    <div class="setting-row">
                        <span class="setting-label">Темная тема для всех сайтов</span>
                        <label class="switch"><input id="cfg-force-dark" class="auto-save" type="checkbox" /><span class="slider"></span></label>
                    </div>
                    <div class="setting-row">
                        <span class="setting-label">Автоматический Picture-in-Picture при смене вкладки</span>
                        <label class="switch"><input id="cfg-auto-pip" class="auto-save" type="checkbox" /><span class="slider"></span></label>
                    </div>
                    <div class="setting-row">
                        <span class="setting-label">Масштаб страниц по умолчанию</span>
                        <select id="cfg-zoom-pct" class="select-box auto-save">
                            <option value="90">90%</option>
                            <option value="100">100%</option>
                            <option value="110">110%</option>
                            <option value="125">125%</option>
                        </select>
                    </div>
                </div>
            </section>

            <section class="settings-section" id="sec-search">
                <h1 class="section-title">Поиск и навигация</h1>
                <div class="card-group lg-surface">
                    <div class="setting-row">
                        <span class="setting-label">Поисковая система</span>
                        <select id="cfg-search-engine" class="select-box auto-save">
                            <option value="duckduckgo">DuckDuckGo</option>
                            <option value="google">Google</option>
                            <option value="yandex">Яндекс</option>
                            <option value="brave">Brave Search</option>
                            <option value="bing">Microsoft Bing</option>
                            <option value="custom">Свой URL (%s)</option>
                        </select>
                    </div>
                    <div class="setting-row">
                        <span class="setting-label">Шаблон своего поиска (%s)</span>
                        <input id="cfg-custom-search-url" class="input-text auto-save" style="width:280px;" type="text" placeholder="https://example.com/search?q=%s" />
                    </div>
                    <div class="setting-row">
                        <span class="setting-label">Поисковые подсказки</span>
                        <label class="switch"><input id="cfg-search-suggestions" class="auto-save" type="checkbox" /><span class="slider"></span></label>
                    </div>
                    <div class="setting-row">
                        <span class="setting-label">Действие при запуске</span>
                        <select id="cfg-startup-mode" class="select-box auto-save">
                            <option value="home">Стартовая страница</option>
                            <option value="custom">Заданный URL</option>
                        </select>
                    </div>
                    <div class="setting-row">
                        <span class="setting-label">Домашняя страница</span>
                        <input id="cfg-custom-homepage" class="input-text auto-save" style="width:280px;" type="text" placeholder="https://duckduckgo.com" />
                    </div>
                    <div class="setting-row">
                        <span class="setting-label">Восстановление вкладок сессии</span>
                        <label class="switch"><input id="cfg-restore-session" class="auto-save" type="checkbox" /><span class="slider"></span></label>
                    </div>
                </div>
            </section>

            <section class="settings-section" id="sec-network">
                <h1 class="section-title">Сеть, Прокси и DNS</h1>
                <div class="card-group lg-surface">
                    <div class="setting-row">
                        <span class="setting-label">Режим прокси</span>
                        <select id="cfg-proxy-mode" class="select-box auto-save">
                            <option value="none">Без прокси</option>
                            <option value="system">Системный прокси</option>
                            <option value="manual">Ручная настройка</option>
                        </select>
                    </div>
                    <div class="setting-row">
                        <span class="setting-label">Тип прокси</span>
                        <select id="cfg-proxy-type" class="select-box auto-save">
                            <option value="http">HTTP</option>
                            <option value="https">HTTPS</option>
                            <option value="socks5">SOCKS5</option>
                        </select>
                    </div>
                    <div class="setting-row">
                        <span class="setting-label">Хост и порт</span>
                        <div style="display:flex; gap:8px;">
                            <input id="cfg-proxy-host" class="input-text auto-save" style="width:180px;" type="text" placeholder="127.0.0.1" />
                            <input id="cfg-proxy-port" class="input-text auto-save" style="width:86px;" type="number" placeholder="8080" />
                        </div>
                    </div>
                    <div class="setting-row">
                        <span class="setting-label">Логин и пароль</span>
                        <div style="display:flex; gap:8px;">
                            <input id="cfg-proxy-user" class="input-text auto-save" style="width:130px;" type="text" placeholder="Логин" />
                            <input id="cfg-proxy-pass" class="input-text auto-save" style="width:130px;" type="password" placeholder="Пароль" />
                        </div>
                    </div>
                    <div class="setting-row">
                        <span class="setting-label">Обход прокси</span>
                        <input id="cfg-proxy-bypass" class="input-text auto-save" style="width:280px;" type="text" placeholder="localhost, 127.0.0.1, *.local" />
                    </div>
                </div>

                <div class="card-group lg-surface">
                    <div class="setting-row">
                        <span class="setting-label">DNS поверх HTTPS (DoH)</span>
                        <label class="switch"><input id="cfg-doh-enabled" class="auto-save" type="checkbox" /><span class="slider"></span></label>
                    </div>
                    <div class="setting-row">
                        <span class="setting-label">Провайдер DoH</span>
                        <select id="cfg-doh-provider" class="select-box auto-save">
                            <option value="cloudflare">Cloudflare (1.1.1.1)</option>
                            <option value="google">Google DNS (8.8.8.8)</option>
                            <option value="quad9">Quad9 (9.9.9.9)</option>
                            <option value="adguard">AdGuard DNS</option>
                            <option value="custom">Свой URL</option>
                        </select>
                    </div>
                    <div class="setting-row">
                        <span class="setting-label">Свой DoH URL</span>
                        <input id="cfg-doh-custom-url" class="input-text auto-save" style="width:280px;" type="text" placeholder="https://cloudflare-dns.com/dns-query" />
                    </div>
                    <div class="setting-row">
                        <span class="setting-label">Протокол QUIC / HTTP3</span>
                        <label class="switch"><input id="cfg-quic-enabled" class="auto-save" type="checkbox" /><span class="slider"></span></label>
                    </div>
                    <div class="setting-row">
                        <span class="setting-label">Отключить IPv6</span>
                        <label class="switch"><input id="cfg-disable-ipv6" class="auto-save" type="checkbox" /><span class="slider"></span></label>
                    </div>
                    <div class="setting-row">
                        <span class="setting-label">Защита от утечек через WebRTC</span>
                        <label class="switch"><input id="cfg-webrtc-protect" class="auto-save" type="checkbox" /><span class="slider"></span></label>
                    </div>
                    <div class="setting-row">
                        <span class="setting-label">Упреждающее разрешение DNS</span>
                        <label class="switch"><input id="cfg-dns-prefetch" class="auto-save" type="checkbox" /><span class="slider"></span></label>
                    </div>
                </div>

                <div class="card-group lg-surface" style="padding:14px 18px; gap:10px;">
                    <span class="setting-label">Правила hosts (IP домен)</span>
                    <textarea id="cfg-custom-hosts" class="textarea-box auto-save" placeholder="127.0.0.1 telemetry.example.com"></textarea>
                </div>
            </section>

            <section class="settings-section" id="sec-privacy">
                <h1 class="section-title">Приватность и Безопасность</h1>
                <div class="card-group lg-surface">
                    <div class="setting-row">
                        <span class="setting-label">Принудительный HTTPS-Only</span>
                        <label class="switch"><input id="cfg-https-only" class="auto-save" type="checkbox" /><span class="slider"></span></label>
                    </div>
                    <div class="setting-row">
                        <span class="setting-label">Защита от цифрового отпечатка</span>
                        <label class="switch"><input id="cfg-anti-fp" class="auto-save" type="checkbox" /><span class="slider"></span></label>
                    </div>
                    <div class="setting-row">
                        <span class="setting-label">Удаление трекинговых параметров из URL</span>
                        <label class="switch"><input id="cfg-strip-tracking" class="auto-save" type="checkbox" /><span class="slider"></span></label>
                    </div>
                    <div class="setting-row">
                        <span class="setting-label">Очистка хранилища при закрытии вкладки</span>
                        <label class="switch"><input id="cfg-isolate-storage" class="auto-save" type="checkbox" /><span class="slider"></span></label>
                    </div>
                    <div class="setting-row">
                        <span class="setting-label">Блокировка камеры</span>
                        <label class="switch"><input id="cfg-block-cam" class="auto-save" type="checkbox" /><span class="slider"></span></label>
                    </div>
                    <div class="setting-row">
                        <span class="setting-label">Блокировка микрофона</span>
                        <label class="switch"><input id="cfg-block-mic" class="auto-save" type="checkbox" /><span class="slider"></span></label>
                    </div>
                    <div class="setting-row">
                        <span class="setting-label">Блокировка геолокации</span>
                        <label class="switch"><input id="cfg-block-geo" class="auto-save" type="checkbox" /><span class="slider"></span></label>
                    </div>
                    <div class="setting-row">
                        <span class="setting-label">Блокировка уведомлений</span>
                        <label class="switch"><input id="cfg-block-notif" class="auto-save" type="checkbox" /><span class="slider"></span></label>
                    </div>
                    <div class="setting-row">
                        <span class="setting-label">User-Agent</span>
                        <select id="cfg-ua-mode" class="select-box auto-save">
                            <option value="default">Системный</option>
                            <option value="chrome_win">Chrome (Windows)</option>
                            <option value="safari_mac">Safari (macOS)</option>
                            <option value="firefox">Firefox</option>
                            <option value="custom">Свой</option>
                        </select>
                    </div>
                    <div class="setting-row">
                        <span class="setting-label">Строка User-Agent</span>
                        <input id="cfg-custom-ua" class="input-text auto-save" style="width:280px;" type="text" placeholder="Mozilla/5.0 ..." />
                    </div>
                    <div class="setting-row">
                        <span class="setting-label">Заголовки DNT и GPC</span>
                        <label class="switch"><input id="cfg-dnt-gpc" class="auto-save" type="checkbox" /><span class="slider"></span></label>
                    </div>
                    <div class="setting-row">
                        <span class="setting-label">Политика Cookie</span>
                        <select id="cfg-cookie-policy" class="select-box auto-save">
                            <option value="block_third_party">Сторонние заблокированы</option>
                            <option value="allow_all">Разрешены все</option>
                            <option value="block_all">Заблокированы все</option>
                        </select>
                    </div>
                    <div class="setting-row">
                        <span class="setting-label">Очистка кэша, Cookie и хранилища</span>
                        <button class="btn" id="btn-clear-browsing-data">Очистить</button>
                    </div>
                </div>

                <div class="card-group lg-surface" style="padding:14px 18px; gap:10px;">
                    <div class="setting-row" style="border:none;">
                        <span class="setting-label">Списки фильтрации</span>
                        <button class="btn" id="btn-update-filters">Обновить по сети</button>
                    </div>
                    <div id="filter-subs-list" class="sub-list"></div>
                    <div style="display:flex; gap:8px;">
                        <input id="input-new-filter-name" class="input-text" style="width:150px;" type="text" placeholder="Название" />
                        <input id="input-new-filter-url" class="input-text" style="flex:1;" type="text" placeholder="https://example.com/hosts.txt" />
                        <button class="btn" id="btn-add-filter">Подключить</button>
                    </div>
                    <textarea id="cfg-custom-domains" class="textarea-box auto-save" placeholder="Заблокированные домены, по одному в строке"></textarea>
                </div>
            </section>

            <section class="settings-section" id="sec-extensions">
                <h1 class="section-title">Расширения и Модули</h1>

                <div class="ext-grid">
                    <div class="ext-card lg-surface">
                        <div class="ext-head">
                            <div class="ext-icon"><svg viewBox="0 0 24 24"><path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z"/></svg></div>
                            <label class="switch"><input id="ext-dark-web" class="auto-save" type="checkbox" /><span class="slider"></span></label>
                        </div>
                        <div>
                            <div class="ext-title">Onyx Dark Web</div>
                            <div class="ext-desc">Перекрашивание светлых страниц в черную тему.</div>
                        </div>
                    </div>

                    <div class="ext-card lg-surface">
                        <div class="ext-head">
                            <div class="ext-icon"><svg viewBox="0 0 24 24"><polygon points="5 3 19 12 5 21 5 3"/></svg></div>
                            <label class="switch"><input id="ext-sponsor-shield" class="auto-save" type="checkbox" /><span class="slider"></span></label>
                        </div>
                        <div>
                            <div class="ext-title">Ad &amp; Sponsor Shield</div>
                            <div class="ext-desc">Пропуск рекламных вставок и интро на видео.</div>
                        </div>
                    </div>

                    <div class="ext-card lg-surface">
                        <div class="ext-head">
                            <div class="ext-icon"><svg viewBox="0 0 24 24"><path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/></svg></div>
                            <label class="switch"><input id="ext-cookie-silence" class="auto-save" type="checkbox" /><span class="slider"></span></label>
                        </div>
                        <div>
                            <div class="ext-title">Cookie Silence</div>
                            <div class="ext-desc">Скрытие баннеров согласия на Cookie.</div>
                        </div>
                    </div>

                    <div class="ext-card lg-surface">
                        <div class="ext-head">
                            <div class="ext-icon"><svg viewBox="0 0 24 24"><rect x="9" y="9" width="13" height="13" rx="3"/><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"/></svg></div>
                            <label class="switch"><input id="ext-clean-copy" class="auto-save" type="checkbox" /><span class="slider"></span></label>
                        </div>
                        <div>
                            <div class="ext-title">Clean Copy &amp; Unblock</div>
                            <div class="ext-desc">Снятие запрета на выделение и копирование.</div>
                        </div>
                    </div>
                </div>

                <div class="card-group lg-surface" style="padding:14px 18px; gap:10px;">
                    <span class="setting-label">Распакованные расширения Chromium</span>
                    <div style="display:flex; gap:8px;">
                        <input id="input-ext-folder" class="input-text" style="flex:1;" type="text" placeholder="C:\extensions\my-extension" />
                        <button class="btn" id="btn-add-unpacked-ext">Подключить папку</button>
                    </div>
                    <div id="unpacked-ext-list" class="sub-list"></div>
                </div>

                <div class="card-group lg-surface" style="padding:14px 18px; gap:10px;">
                    <div class="setting-row" style="border:none;">
                        <span class="setting-label">UserScript &amp; CSS Studio</span>
                        <label class="switch"><input id="ext-studio-enabled" class="auto-save" type="checkbox" /><span class="slider"></span></label>
                    </div>
                    <div style="display:flex; gap:8px;">
                        <input id="us-name" class="input-text" style="width:190px;" type="text" placeholder="Название" />
                        <input id="us-domain" class="input-text" style="flex:1;" type="text" placeholder="Домен (* или example.com)" />
                        <button class="btn btn-primary" id="btn-add-userscript">Добавить</button>
                    </div>
                    <div style="display:grid; grid-template-columns:1fr 1fr; gap:8px;">
                        <textarea id="us-js" class="textarea-box" placeholder="JavaScript"></textarea>
                        <textarea id="us-css" class="textarea-box" placeholder="CSS"></textarea>
                    </div>
                    <div id="userscripts-list" class="sub-list"></div>
                </div>
            </section>

            <section class="settings-section" id="sec-system">
                <h1 class="section-title">Производительность и Система</h1>
                <div class="card-group lg-surface">
                    <div class="setting-row">
                        <span class="setting-label">Аппаратное ускорение GPU</span>
                        <label class="switch"><input id="cfg-hw-accel" class="auto-save" type="checkbox" /><span class="slider"></span></label>
                    </div>
                    <div class="setting-row">
                        <span class="setting-label">Автоматическая заморозка фоновых вкладок</span>
                        <select id="cfg-auto-cryo" class="select-box auto-save">
                            <option value="0">Выкл</option>
                            <option value="900">Через 15 мин</option>
                            <option value="3600">Через 1 час</option>
                        </select>
                    </div>
                    <div class="setting-row">
                        <span class="setting-label">Плавная прокрутка страниц</span>
                        <label class="switch"><input id="cfg-smooth-scroll" class="auto-save" type="checkbox" /><span class="slider"></span></label>
                    </div>
                    <div class="setting-row">
                        <span class="setting-label">Сетевая предзагрузка страниц</span>
                        <label class="switch"><input id="cfg-page-preload" class="auto-save" type="checkbox" /><span class="slider"></span></label>
                    </div>
                    <div class="setting-row">
                        <span class="setting-label">Папка для загрузок</span>
                        <div style="display:flex; gap:8px;">
                            <input id="cfg-download-dir" class="input-text auto-save" style="width:240px;" type="text" />
                            <button class="btn" id="btn-open-dl-folder">Открыть</button>
                        </div>
                    </div>
                </div>
            </section>

            <section class="settings-section" id="sec-profile">
                <h1 class="section-title">Профиль и Синхронизация</h1>
                <div class="card-group lg-surface">
                    <div class="setting-row">
                        <span class="setting-label">Импорт из другого браузера</span>
                        <select id="import-source" class="select-box" style="min-width:230px;">
                            <option value="">Поиск профилей...</option>
                        </select>
                    </div>
                    <div class="setting-row">
                        <span class="setting-label">Закладки и история</span>
                        <div style="display:flex; gap:8px;">
                            <button class="btn" id="btn-import-source">Импортировать</button>
                            <button class="btn" id="btn-import-html">bookmarks.html</button>
                            <button class="btn" id="btn-import-csv">passwords.csv</button>
                        </div>
                    </div>
                    <div class="setting-row">
                        <span class="setting-label">Браузер по умолчанию</span>
                        <button class="btn btn-primary" id="btn-default-browser">Сделать Onyx браузером по умолчанию</button>
                    </div>
                </div>
            </section>

            <section class="settings-section" id="sec-about">
                <h1 class="section-title">О браузере и Обновления</h1>
                <div class="card-group lg-surface">
                    <div class="setting-row">
                        <span class="setting-label">Текущая версия</span>
                        <span class="setting-value">Onyx v__APP_VERSION__</span>
                    </div>
                    <div class="setting-row">
                        <span class="setting-label">Состояние обновления</span>
                        <span class="setting-value" id="about-status">Проверка обновлений...</span>
                    </div>
                    <div class="setting-row">
                        <span class="setting-label">Автоматически устанавливать обновления в фоне</span>
                        <label class="switch"><input id="cfg-auto-update" class="auto-save" type="checkbox" /><span class="slider"></span></label>
                    </div>
                    <div class="setting-row">
                        <span class="setting-label">Проверка и установка</span>
                        <div style="display:flex; gap:8px;">
                            <button class="btn" id="btn-check-update">Проверить сейчас</button>
                            <button class="btn btn-primary" id="btn-apply-update">Перезапустить и обновить</button>
                        </div>
                    </div>
                </div>
            </section>
        </main>
    </div>
</div>

<div id="save-pill" class="lg-surface">Сохранено</div>

<script>
const PAGE_MODE = "__PAGE_MODE__";
const ENGINE_IMAGES = __ENGINE_ICONS__;
const DICT = __DICT__;
const RUDICT = {};
Object.keys(DICT).forEach(function(k) { RUDICT[DICT[k]] = k; });

function translateDom() {
    const map = (CFG.language === "en") ? DICT : RUDICT;
    const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
    const nodes = [];
    while (walker.nextNode()) nodes.push(walker.currentNode);
    nodes.forEach(function(n) {
        const raw = n.nodeValue;
        if (!raw) return;
        const key = raw.trim();
        if (key && map[key]) {
            n.nodeValue = raw.replace(key, map[key]);
        }
    });
    document.querySelectorAll("[title],[placeholder]").forEach(function(el) {
        ["title", "placeholder"].forEach(function(attr) {
            const v = el.getAttribute(attr);
            if (v && map[v]) el.setAttribute(attr, map[v]);
        });
    });
}
let CFG = __INITIAL_CONFIG__;
let STATE = __INITIAL_STATE__;

function sendCmd(payload) {
    try {
        if (window.ipc && window.ipc.postMessage) {
            window.ipc.postMessage(JSON.stringify(payload));
        }
    } catch (_) {}
}

function applyGlassMode() {
    document.body.setAttribute("data-glass", CFG.glass_intensity || "deep");
}

function byId(id, fn) {
    const el = document.getElementById(id);
    if (el) el.addEventListener("click", fn);
}

let pillTimer = null;
function showSavedPill() {
    const p = document.getElementById("save-pill");
    p.classList.add("visible");
    if (pillTimer) clearTimeout(pillTimer);
    pillTimer = setTimeout(function() {
        p.classList.remove("visible");
    }, 1500);
}

function getFaviconElement(title, url) {
    const wrap = document.createElement("div");
    wrap.className = "fav-icon lg-surface";
    try {
        const u = new URL(url);
        if (u.hostname) {
            const img = document.createElement("img");
            img.src = "https://icons.duckduckgo.com/ip3/" + encodeURIComponent(u.hostname) + ".ico";
            img.onerror = function() {
                img.remove();
                wrap.textContent = (title || u.hostname).substring(0, 2).toUpperCase();
            };
            wrap.appendChild(img);
            return wrap;
        }
    } catch (_) {}
    wrap.textContent = (title || "WB").substring(0, 2).toUpperCase();
    return wrap;
}

function renderHome() {
    const grid = document.getElementById("favorites-grid");
    grid.innerHTML = "";
    const maxTiles = Math.max(1, CFG.tiles_rows || 1) * 6;
    const links = (CFG.quick_links || []).slice(0, maxTiles);

    grid.style.display = CFG.show_tiles === false ? "none" : "grid";

    links.forEach(function(item, idx) {
        const card = document.createElement("div");
        card.className = "fav-item";

        const icon = getFaviconElement(item.title, item.url);

        const title = document.createElement("div");
        title.className = "fav-title";
        title.textContent = item.title || item.url;

        const del = document.createElement("button");
        del.className = "fav-remove";
        del.title = "Удалить";
        del.innerHTML = '<svg viewBox="0 0 24 24"><path d="M18 6L6 18M6 6l12 12"/></svg>';
        del.addEventListener("click", function(e) {
            e.stopPropagation();
            CFG.quick_links.splice(idx, 1);
            sendCmd({ cmd: "update_config", config: CFG });
            renderHome();
        });

        card.appendChild(icon);
        card.appendChild(title);
        card.appendChild(del);
        card.addEventListener("click", function() {
            sendCmd({ cmd: "navigate", url: item.url });
        });
        card.addEventListener("contextmenu", function(e) {
            e.preventDefault();
            e.stopPropagation();
            CFG.quick_links.splice(idx, 1);
            sendCmd({ cmd: "update_config", config: CFG });
            renderHome();
        });
        grid.appendChild(card);
    });

    const addTile = document.createElement("div");
    addTile.className = "fav-item";
    const addIcon = document.createElement("div");
    addIcon.className = "fav-icon lg-surface";
    addIcon.innerHTML = '<svg viewBox="0 0 24 24"><path d="M12 5v14M5 12h14"/></svg>';
    const addLabel = document.createElement("div");
    addLabel.className = "fav-title";
    addLabel.textContent = "Добавить";
    addTile.appendChild(addIcon);
    addTile.appendChild(addLabel);
    addTile.addEventListener("click", function() {
        document.getElementById("modal-site-title").value = "";
        document.getElementById("modal-site-url").value = "";
        document.getElementById("modal-add-site").classList.add("open");
        document.getElementById("modal-site-title").focus();
    });
    grid.appendChild(addTile);
}

let suggestAbort = null;

function localMatch(text, q) {
    if (!text) return 0;
    const t = String(text).toLowerCase();
    if (t.startsWith(q)) return 3;
    if (t.indexOf(" " + q) !== -1
        || t.indexOf("." + q) !== -1
        || t.indexOf("/" + q) !== -1
        || t.indexOf("-" + q) !== -1
        || t.indexOf("_" + q) !== -1) {
        return 2;
    }
    if (q.length >= 2 && t.indexOf(q) !== -1) return 1;
    return 0;
}

function attachHomeSearch() {
    const input = document.getElementById("home-search-input");
    const dropdown = document.getElementById("suggestions-dropdown");

    function closeList() {
        dropdown.style.display = "none";
    }

    function paint(rows) {
        dropdown.innerHTML = "";
        const magnifier = '<svg viewBox="0 0 24 24"><circle cx="11" cy="11" r="7"/><path d="M20 20l-3.8-3.8"/></svg>';
        rows.slice(0, 6).forEach(function(r) {
            const row = document.createElement("div");
            row.className = "suggestion-item";
            row.innerHTML = '<div class="suggestion-left">' + (r.icon || magnifier) + '<span></span></div><span class="fav-badge"></span>';
            row.querySelector(".suggestion-left span").textContent = r.text;
            row.querySelector(".fav-badge").textContent = r.tag;
            row.addEventListener("mousedown", function(e) {
                e.preventDefault();
                closeList();
                sendCmd({ cmd: "navigate", url: r.target });
            });
            dropdown.appendChild(row);
        });
        dropdown.style.display = rows.length ? "block" : "none";
    }

    function faviconFor(url) {
        try {
            const host = new URL(url).hostname;
            if (host) {
                return '<img src="https://icons.duckduckgo.com/ip3/' + encodeURIComponent(host) + '.ico" onerror="this.style.display=\'none\'" style="width:14px;height:14px;border-radius:3px;" />';
            }
        } catch (_) {}
        return null;
    }

    input.addEventListener("keydown", function(e) {
        if (e.key === "Enter") {
            e.preventDefault();
            const v = this.value.trim();
            closeList();
            if (v) {
                sendCmd({ cmd: "navigate", url: v });
            }
        } else if (e.key === "Escape") {
            closeList();
        }
    });

    input.addEventListener("input", function() {
        const q = this.value.trim();
        if (!q) {
            closeList();
            return;
        }

        const rows = [];
        const seen = {};
        const ql = q.toLowerCase();
        (CFG.quick_links || []).forEach(function(l) {
            if (Math.max(localMatch(l.title, ql), localMatch(l.url, ql)) > 0) {
                if (seen[l.url]) return;
                seen[l.url] = true;
                rows.push({ text: l.title, target: l.url, tag: "Избранное", icon: faviconFor(l.url) });
            }
        });
        (STATE && STATE.history ? STATE.history : []).forEach(function(h) {
            if (rows.length >= 5) return;
            if (Math.max(localMatch(h.title, ql), localMatch(h.url, ql)) > 0) {
                if (seen[h.url]) return;
                seen[h.url] = true;
                rows.push({ text: h.title || h.url, target: h.url, tag: "История", icon: faviconFor(h.url) });
            }
        });
        paint(rows);

        if (!CFG.search_suggestions || q.length < 2) {
            return;
        }
        if (suggestAbort) {
            try { suggestAbort.abort(); } catch (_) {}
        }
        suggestAbort = new AbortController();
        fetch("https://duckduckgo.com/ac/?q=" + encodeURIComponent(q) + "&type=list", {
            signal: suggestAbort.signal
        })
        .then(function(r) { return r.json(); })
        .then(function(data) {
            let phrases = [];
            if (Array.isArray(data) && Array.isArray(data[1])) phrases = data[1];
            else if (Array.isArray(data)) phrases = data.map(function(x) { return x.phrase || ""; }).filter(Boolean);

            const fresh = [];
            const freshSeen = {};
            (CFG.quick_links || []).forEach(function(l) {
                if (Math.max(localMatch(l.title, ql), localMatch(l.url, ql)) > 0) {
                    if (freshSeen[l.url]) return;
                    freshSeen[l.url] = true;
                    fresh.push({ text: l.title, target: l.url, tag: "Избранное", icon: faviconFor(l.url) });
                }
            });
            (STATE && STATE.history ? STATE.history : []).forEach(function(h) {
                if (fresh.length >= 5) return;
                if (Math.max(localMatch(h.title, ql), localMatch(h.url, ql)) > 0) {
                    if (freshSeen[h.url]) return;
                    freshSeen[h.url] = true;
                    fresh.push({ text: h.title || h.url, target: h.url, tag: "История", icon: faviconFor(h.url) });
                }
            });
            phrases.forEach(function(p) {
                if (fresh.length < 6) fresh.push({ text: p, target: p, tag: "Поиск", icon: null });
            });
            if (document.activeElement === input) {
                paint(fresh);
            }
        })
        .catch(function() {});
    });

    document.addEventListener("mousedown", function(e) {
        if (!e.target.closest(".search-wrapper")) {
            closeList();
        }
    });
}

function openSpotlight() {
    const bd = document.getElementById("spotlight-backdrop");
    const inp = document.getElementById("spotlight-input");
    bd.classList.add("open");
    inp.value = "";
    renderSpotlightList("");
    inp.focus();
}

function closeSpotlight() {
    document.getElementById("spotlight-backdrop").classList.remove("open");
}

function renderSpotlightList(q) {
    const listEl = document.getElementById("spotlight-list");
    listEl.innerHTML = "";
    const query = (q || "").trim().toLowerCase();
    const entries = [];

    if (STATE && STATE.tabs) {
        STATE.tabs.forEach(function(t) {
            entries.push({
                title: "Вкладка: " + (t.title || t.url),
                badge: "Открыть",
                run: function() { sendCmd({ cmd: "switch_tab", tab_id: t.id }); }
            });
        });
    }

    const actions = [
        { title: "Настройки", badge: "onyx://settings", run: function() { sendCmd({ cmd: "navigate", url: "onyx://settings" }); } },
        { title: "Расширения", badge: "onyx://extensions", run: function() { sendCmd({ cmd: "navigate", url: "onyx://extensions" }); } },
        { title: "Новая вкладка", badge: "Ctrl+T", run: function() { sendCmd({ cmd: "new_tab", url: "onyx://home" }); } },
        { title: "Режим Дзен", badge: "F11", run: function() { sendCmd({ cmd: "hotkey", action: "toggle_zen" }); } },
        { title: "Очистка кэша и Cookie", badge: "Данные", run: function() { sendCmd({ cmd: "clear_browsing_data" }); } }
    ];
    actions.forEach(function(a) { entries.push(a); });

    const filtered = entries.filter(function(e) {
        return !query || e.title.toLowerCase().indexOf(query) !== -1 || e.badge.toLowerCase().indexOf(query) !== -1;
    });

    if (query) {
        filtered.unshift({
            title: "Перейти: " + q.trim(),
            badge: "Адрес",
            run: function() { sendCmd({ cmd: "navigate", url: q.trim() }); }
        });
    }

    filtered.slice(0, 8).forEach(function(item) {
        const row = document.createElement("div");
        row.className = "spot-item";
        row.innerHTML = '<span class="spot-title"></span><span class="spot-badge"></span>';
        row.querySelector(".spot-title").textContent = item.title;
        row.querySelector(".spot-badge").textContent = item.badge;
        row.addEventListener("click", function() {
            closeSpotlight();
            item.run();
        });
        listEl.appendChild(row);
    });
}

document.getElementById("spotlight-input").addEventListener("input", function() {
    renderSpotlightList(this.value);
});
document.getElementById("spotlight-input").addEventListener("keydown", function(e) {
    if (e.key === "Escape") {
        closeSpotlight();
    } else if (e.key === "Enter") {
        const first = document.querySelector("#spotlight-list .spot-item");
        if (first) first.click();
    }
});
document.getElementById("spotlight-backdrop").addEventListener("click", function(e) {
    if (e.target.id === "spotlight-backdrop") closeSpotlight();
});

function renderFilterSubscriptions() {
    const container = document.getElementById("filter-subs-list");
    container.innerHTML = "";
    (CFG.filter_subscriptions || []).forEach(function(sub, idx) {
        const row = document.createElement("div");
        row.className = "setting-row";
        row.style.minHeight = "38px";

        const label = document.createElement("span");
        label.className = "setting-label";
        label.textContent = sub.name + " · " + (sub.rule_count || 0) + " правил · " + (sub.last_updated || "Активно");

        const right = document.createElement("div");
        right.style.display = "flex";
        right.style.alignItems = "center";
        right.style.gap = "8px";

        const sw = document.createElement("label");
        sw.className = "switch";
        const chk = document.createElement("input");
        chk.type = "checkbox";
        chk.checked = !!sub.enabled;
        chk.addEventListener("change", function() {
            CFG.filter_subscriptions[idx].enabled = this.checked;
            triggerAutoSave();
        });
        const sl = document.createElement("span");
        sl.className = "slider";
        sw.appendChild(chk);
        sw.appendChild(sl);

        const delBtn = document.createElement("button");
        delBtn.className = "btn";
        delBtn.textContent = "Удалить";
        delBtn.addEventListener("click", function() {
            CFG.filter_subscriptions.splice(idx, 1);
            renderFilterSubscriptions();
            triggerAutoSave();
        });

        right.appendChild(sw);
        right.appendChild(delBtn);
        row.appendChild(label);
        row.appendChild(right);
        container.appendChild(row);
    });
}

function renderUnpackedExtensions() {
    const container = document.getElementById("unpacked-ext-list");
    container.innerHTML = "";
    (CFG.unpacked_extension_paths || []).forEach(function(p, idx) {
        const row = document.createElement("div");
        row.className = "setting-row";
        row.style.minHeight = "36px";
        const span = document.createElement("span");
        span.className = "setting-label";
        span.textContent = p;
        const del = document.createElement("button");
        del.className = "btn";
        del.textContent = "Отключить";
        del.addEventListener("click", function() {
            CFG.unpacked_extension_paths.splice(idx, 1);
            renderUnpackedExtensions();
            triggerAutoSave();
        });
        row.appendChild(span);
        row.appendChild(del);
        container.appendChild(row);
    });
}

function renderUserScripts() {
    const container = document.getElementById("userscripts-list");
    container.innerHTML = "";
    (CFG.custom_userscripts || []).forEach(function(us, idx) {
        const row = document.createElement("div");
        row.className = "setting-row";
        row.style.minHeight = "38px";
        const span = document.createElement("span");
        span.className = "setting-label";
        span.textContent = us.name + " [" + us.domain_pattern + "]";

        const right = document.createElement("div");
        right.style.display = "flex";
        right.style.alignItems = "center";
        right.style.gap = "8px";

        const sw = document.createElement("label");
        sw.className = "switch";
        const chk = document.createElement("input");
        chk.type = "checkbox";
        chk.checked = !!us.enabled;
        chk.addEventListener("change", function() {
            CFG.custom_userscripts[idx].enabled = this.checked;
            triggerAutoSave();
        });
        const sl = document.createElement("span");
        sl.className = "slider";
        sw.appendChild(chk);
        sw.appendChild(sl);

        const del = document.createElement("button");
        del.className = "btn";
        del.textContent = "Удалить";
        del.addEventListener("click", function() {
            CFG.custom_userscripts.splice(idx, 1);
            renderUserScripts();
            triggerAutoSave();
        });

        right.appendChild(sw);
        right.appendChild(del);
        row.appendChild(span);
        row.appendChild(right);
        container.appendChild(row);
    });
}

function wallpaperLabel() {
    const el = document.getElementById("wallpaper-name");
    if (!el) return;
    const p = CFG.home_wallpaper || "";
    if (!p) {
        el.textContent = CFG.language === "en" ? "Not set" : "Не задан";
    } else {
        const parts = p.split(/[\\/]/);
        el.textContent = parts[parts.length - 1] || p;
        el.title = p;
    }
}

function populateSettingsForm() {
    document.getElementById("cfg-language").value = CFG.language || "ru";
    const autoUpdate = document.getElementById("cfg-auto-update");
    if (autoUpdate) autoUpdate.checked = CFG.auto_update !== false;
    renderUpdateStatus();
    wallpaperLabel();
    const autoPip = document.getElementById("cfg-auto-pip");
    if (autoPip) autoPip.checked = CFG.auto_pip !== false;
    document.getElementById("cfg-glass-intensity").value = CFG.glass_intensity || "deep";
    document.getElementById("cfg-compact-tabs").checked = !!CFG.compact_tabs;
    document.getElementById("cfg-zen-mode").checked = !!CFG.zen_mode;
    document.getElementById("cfg-force-dark").checked = !!CFG.force_dark_web;
    document.getElementById("cfg-zoom-pct").value = String(CFG.default_zoom_percent || 100);

    document.getElementById("cfg-search-engine").value = CFG.search_engine || "duckduckgo";
    document.getElementById("cfg-custom-search-url").value = CFG.custom_search_url || "https://duckduckgo.com/?q=%s";
    document.getElementById("cfg-search-suggestions").checked = CFG.search_suggestions !== false;
    document.getElementById("cfg-startup-mode").value = CFG.startup_mode || "home";
    document.getElementById("cfg-custom-homepage").value = CFG.custom_homepage || "https://duckduckgo.com";
    document.getElementById("cfg-restore-session").checked = !!CFG.restore_session;

    document.getElementById("cfg-proxy-mode").value = CFG.proxy_mode || "none";
    document.getElementById("cfg-proxy-type").value = CFG.proxy_type || "http";
    document.getElementById("cfg-proxy-host").value = CFG.proxy_host || "127.0.0.1";
    document.getElementById("cfg-proxy-port").value = String(CFG.proxy_port || 8080);
    document.getElementById("cfg-proxy-user").value = CFG.proxy_username || "";
    document.getElementById("cfg-proxy-pass").value = CFG.proxy_password || "";
    document.getElementById("cfg-proxy-bypass").value = CFG.proxy_bypass_rules || "localhost, 127.0.0.1, ::1, *.local";

    document.getElementById("cfg-doh-enabled").checked = CFG.doh_enabled !== false;
    document.getElementById("cfg-doh-provider").value = CFG.doh_provider || "cloudflare";
    document.getElementById("cfg-doh-custom-url").value = CFG.doh_custom_url || "https://cloudflare-dns.com/dns-query";
    document.getElementById("cfg-quic-enabled").checked = CFG.quic_enabled !== false;
    document.getElementById("cfg-disable-ipv6").checked = !!CFG.disable_ipv6;
    document.getElementById("cfg-webrtc-protect").checked = CFG.webrtc_leak_protection !== false;
    document.getElementById("cfg-dns-prefetch").checked = !!CFG.dns_prefetch_enabled;
    document.getElementById("cfg-custom-hosts").value = CFG.custom_hosts_rules || "";

    document.getElementById("cfg-https-only").checked = CFG.https_only_mode !== false;
    document.getElementById("cfg-anti-fp").checked = CFG.anti_fingerprint !== false;
    document.getElementById("cfg-strip-tracking").checked = CFG.strip_tracking_params !== false;
    document.getElementById("cfg-isolate-storage").checked = !!CFG.isolate_tab_storage;
    document.getElementById("cfg-block-cam").checked = CFG.block_camera !== false;
    document.getElementById("cfg-block-mic").checked = CFG.block_microphone !== false;
    document.getElementById("cfg-block-geo").checked = CFG.block_geolocation !== false;
    document.getElementById("cfg-block-notif").checked = CFG.block_notifications !== false;
    document.getElementById("cfg-ua-mode").value = CFG.user_agent_mode || "default";
    document.getElementById("cfg-custom-ua").value = CFG.custom_user_agent || "";
    document.getElementById("cfg-dnt-gpc").checked = CFG.send_do_not_track !== false;
    document.getElementById("cfg-cookie-policy").value = CFG.cookie_policy || "block_third_party";
    document.getElementById("cfg-custom-domains").value = (CFG.custom_blocked_domains || []).join("\n");

    document.getElementById("ext-dark-web").checked = !!CFG.ext_dark_web;
    document.getElementById("ext-sponsor-shield").checked = CFG.ext_sponsor_shield !== false;
    document.getElementById("ext-cookie-silence").checked = CFG.ext_cookie_silence !== false;
    document.getElementById("ext-clean-copy").checked = CFG.ext_clean_copy !== false;
    document.getElementById("ext-studio-enabled").checked = CFG.ext_studio_enabled !== false;

    document.getElementById("cfg-hw-accel").checked = CFG.hardware_acceleration !== false;
    document.getElementById("cfg-auto-cryo").value = String(CFG.auto_cryo_seconds !== undefined ? CFG.auto_cryo_seconds : 900);
    document.getElementById("cfg-smooth-scroll").checked = CFG.smooth_scrolling !== false;
    document.getElementById("cfg-page-preload").checked = !!CFG.page_preload;
    document.getElementById("cfg-download-dir").value = CFG.download_directory || "";

    renderFilterSubscriptions();
    renderUnpackedExtensions();
    renderUserScripts();
}

function collectSettingsFromForm() {
    CFG.language = document.getElementById("cfg-language").value || "ru";
    const autoUpdate = document.getElementById("cfg-auto-update");
    if (autoUpdate) CFG.auto_update = autoUpdate.checked;
    const autoPip = document.getElementById("cfg-auto-pip");
    if (autoPip) CFG.auto_pip = autoPip.checked;
    CFG.glass_intensity = document.getElementById("cfg-glass-intensity").value;
    CFG.compact_tabs = document.getElementById("cfg-compact-tabs").checked;
    CFG.zen_mode = document.getElementById("cfg-zen-mode").checked;
    CFG.force_dark_web = document.getElementById("cfg-force-dark").checked;
    CFG.default_zoom_percent = parseInt(document.getElementById("cfg-zoom-pct").value, 10) || 100;

    CFG.search_engine = document.getElementById("cfg-search-engine").value;
    CFG.custom_search_url = document.getElementById("cfg-custom-search-url").value.trim() || "https://duckduckgo.com/?q=%s";
    CFG.search_suggestions = document.getElementById("cfg-search-suggestions").checked;
    CFG.startup_mode = document.getElementById("cfg-startup-mode").value;
    CFG.custom_homepage = document.getElementById("cfg-custom-homepage").value.trim() || "https://duckduckgo.com";
    CFG.restore_session = document.getElementById("cfg-restore-session").checked;

    CFG.proxy_mode = document.getElementById("cfg-proxy-mode").value;
    CFG.proxy_type = document.getElementById("cfg-proxy-type").value;
    CFG.proxy_host = document.getElementById("cfg-proxy-host").value.trim() || "127.0.0.1";
    CFG.proxy_port = parseInt(document.getElementById("cfg-proxy-port").value, 10) || 8080;
    CFG.proxy_username = document.getElementById("cfg-proxy-user").value.trim();
    CFG.proxy_password = document.getElementById("cfg-proxy-pass").value;
    CFG.proxy_bypass_rules = document.getElementById("cfg-proxy-bypass").value.trim();

    CFG.doh_enabled = document.getElementById("cfg-doh-enabled").checked;
    CFG.doh_provider = document.getElementById("cfg-doh-provider").value;
    CFG.doh_custom_url = document.getElementById("cfg-doh-custom-url").value.trim() || "https://cloudflare-dns.com/dns-query";
    CFG.quic_enabled = document.getElementById("cfg-quic-enabled").checked;
    CFG.disable_ipv6 = document.getElementById("cfg-disable-ipv6").checked;
    CFG.webrtc_leak_protection = document.getElementById("cfg-webrtc-protect").checked;
    CFG.dns_prefetch_enabled = document.getElementById("cfg-dns-prefetch").checked;
    CFG.custom_hosts_rules = document.getElementById("cfg-custom-hosts").value;

    CFG.https_only_mode = document.getElementById("cfg-https-only").checked;
    CFG.anti_fingerprint = document.getElementById("cfg-anti-fp").checked;
    CFG.strip_tracking_params = document.getElementById("cfg-strip-tracking").checked;
    CFG.isolate_tab_storage = document.getElementById("cfg-isolate-storage").checked;
    CFG.block_camera = document.getElementById("cfg-block-cam").checked;
    CFG.block_microphone = document.getElementById("cfg-block-mic").checked;
    CFG.block_geolocation = document.getElementById("cfg-block-geo").checked;
    CFG.block_notifications = document.getElementById("cfg-block-notif").checked;
    CFG.user_agent_mode = document.getElementById("cfg-ua-mode").value;
    CFG.custom_user_agent = document.getElementById("cfg-custom-ua").value.trim();
    const dntGpc = document.getElementById("cfg-dnt-gpc").checked;
    CFG.send_do_not_track = dntGpc;
    CFG.send_gpc = dntGpc;
    CFG.cookie_policy = document.getElementById("cfg-cookie-policy").value;

    const rawDomains = document.getElementById("cfg-custom-domains").value || "";
    CFG.custom_blocked_domains = rawDomains.split("\n").map(function(s) { return s.trim(); }).filter(Boolean);

    CFG.ext_dark_web = document.getElementById("ext-dark-web").checked;
    CFG.ext_sponsor_shield = document.getElementById("ext-sponsor-shield").checked;
    CFG.ext_cookie_silence = document.getElementById("ext-cookie-silence").checked;
    CFG.ext_clean_copy = document.getElementById("ext-clean-copy").checked;
    CFG.ext_studio_enabled = document.getElementById("ext-studio-enabled").checked;

    CFG.hardware_acceleration = document.getElementById("cfg-hw-accel").checked;
    CFG.auto_cryo_seconds = parseInt(document.getElementById("cfg-auto-cryo").value, 10) || 0;
    CFG.smooth_scrolling = document.getElementById("cfg-smooth-scroll").checked;
    CFG.page_preload = document.getElementById("cfg-page-preload").checked;
    CFG.download_directory = document.getElementById("cfg-download-dir").value.trim();
}

let saveDebounce = null;
function triggerAutoSave() {
    collectSettingsFromForm();
    applyGlassMode();
    if (saveDebounce) clearTimeout(saveDebounce);
    saveDebounce = setTimeout(function() {
        sendCmd({ cmd: "update_config", config: CFG });
        showSavedPill();
    }, 180);
}

function attachAutoSaveListeners() {
    document.querySelectorAll(".auto-save").forEach(function(el) {
        const isTextInput = (el.tagName === "INPUT" && (el.type === "text" || el.type === "number" || el.type === "password")) || el.tagName === "TEXTAREA";
        el.addEventListener(isTextInput ? "input" : "change", function() {
            triggerAutoSave();
        });
    });
}

let __pageSig = { value: "" };

window.__onyxUpdateInternal = function(st) {
    STATE = st;
    if (st && st.config) {
        CFG = st.config;
        applyGlassMode();
    }
    const sig = (st && st.tabs ? st.tabs.length : 0) + "|" +
        (st && st.history ? st.history.length : 0) + "|" +
        JSON.stringify(CFG).length + "|" +
        (st && st.update_status ? st.update_status : "") + "|" +
        (st && st.update_ready ? "1" : "0");
    if (sig === __pageSig.value) {
        return;
    }
    __pageSig.value = sig;
    if (PAGE_MODE === "home") {
        applyHomeChrome();
        renderHome();
    } else if (PAGE_MODE === "settings" || PAGE_MODE === "extensions") {
        wallpaperLabel();
        renderUpdateStatus();
    } else if (PAGE_MODE === "history") {
        renderHistory();
    } else {
        wallpaperLabel();
    }
    translateDom();
};

function historyFavicon(url) {
    try {
        const host = new URL(url).hostname;
        if (host) {
            return '<img src="https://icons.duckduckgo.com/ip3/' + encodeURIComponent(host) + '.ico" onerror="this.style.display=\'none\'" />';
        }
    } catch (_) {}
    return '<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="9"/><path d="M3.6 9h16.8M3.6 15h16.8"/></svg>';
}

function renderHistory() {
    const list = document.getElementById("history-list");
    if (!list) return;
    const entries = (STATE && STATE.history) ? STATE.history : [];
    list.innerHTML = "";
    if (!entries.length) {
        const empty = document.createElement("div");
        empty.className = "history-empty";
        empty.textContent = "Нет посещенных страниц";
        list.appendChild(empty);
        return;
    }
    entries.forEach(function(h) {
        const row = document.createElement("div");
        row.className = "history-row";
        row.innerHTML = '<div class="history-fav">' + historyFavicon(h.url) + '</div><div class="history-main"><span class="history-title"></span><span class="history-url"></span></div>';
        row.querySelector(".history-title").textContent = h.title || h.url;
        row.querySelector(".history-url").textContent = h.url;
        row.addEventListener("click", function() {
            sendCmd({ cmd: "navigate", url: h.url });
        });
        list.appendChild(row);
    });
}

window.__onyxOpenSpotlight = function() {
    openSpotlight();
};

document.getElementById("btn-modal-cancel").addEventListener("click", function() {
    document.getElementById("modal-add-site").classList.remove("open");
});
document.getElementById("btn-modal-save").addEventListener("click", function() {
    const title = document.getElementById("modal-site-title").value.trim();
    let url = document.getElementById("modal-site-url").value.trim();
    if (!url) return;
    if (!url.startsWith("http://") && !url.startsWith("https://") && !url.startsWith("onyx://")) {
        url = "https://" + url;
    }
    if (!CFG.quick_links) CFG.quick_links = [];
    CFG.quick_links.push({
        title: title || url.replace(/^https?:\/\//, ""),
        url: url
    });
    document.getElementById("modal-add-site").classList.remove("open");
    sendCmd({ cmd: "update_config", config: CFG });
    renderHome();
});

function switchSettingsSection(secId) {
    document.querySelectorAll(".nav-tab").forEach(function(b) {
        b.classList.toggle("active", b.getAttribute("data-sec") === secId);
    });
    document.querySelectorAll(".settings-section").forEach(function(s) {
        s.classList.toggle("active", s.id === secId);
    });
}

document.querySelectorAll(".nav-tab").forEach(function(btn) {
    btn.addEventListener("click", function() {
        switchSettingsSection(this.getAttribute("data-sec"));
    });
});

byId("btn-clear-browsing-data", function() {
    try { localStorage.clear(); sessionStorage.clear(); } catch (_) {}
    sendCmd({ cmd: "clear_browsing_data" });
});

byId("btn-add-filter", function() {
    const name = document.getElementById("input-new-filter-name").value.trim();
    const url = document.getElementById("input-new-filter-url").value.trim();
    if (!url) return;
    if (!CFG.filter_subscriptions) CFG.filter_subscriptions = [];
    CFG.filter_subscriptions.push({
        name: name || "Внешний список",
        url: url,
        enabled: true,
        rule_count: 0,
        last_updated: "Ожидает обновления"
    });
    document.getElementById("input-new-filter-name").value = "";
    document.getElementById("input-new-filter-url").value = "";
    renderFilterSubscriptions();
    triggerAutoSave();
});

byId("btn-update-filters", function() {
    collectSettingsFromForm();
    sendCmd({ cmd: "update_filter_lists", config: CFG });
});

byId("btn-add-unpacked-ext", function() {
    const p = document.getElementById("input-ext-folder").value.trim();
    if (!p) return;
    sendCmd({ cmd: "load_unpacked_extension", path: p });
    document.getElementById("input-ext-folder").value = "";
});

byId("btn-add-userscript", function() {
    const name = document.getElementById("us-name").value.trim();
    const domain = document.getElementById("us-domain").value.trim() || "*";
    const js = document.getElementById("us-js").value;
    const css = document.getElementById("us-css").value;
    if (!name && !js && !css) return;
    if (!CFG.custom_userscripts) CFG.custom_userscripts = [];
    CFG.custom_userscripts.push({
        id: Date.now(),
        name: name || "Пользовательский модуль",
        domain_pattern: domain,
        enabled: true,
        js_code: js,
        css_code: css
    });
    document.getElementById("us-name").value = "";
    document.getElementById("us-domain").value = "";
    document.getElementById("us-js").value = "";
    document.getElementById("us-css").value = "";
    renderUserScripts();
    triggerAutoSave();
});

byId("btn-open-dl-folder", function() {
    collectSettingsFromForm();
    sendCmd({ cmd: "open_downloads" });
});

byId("btn-pick-wallpaper", function() {
    sendCmd({ cmd: "pick_wallpaper" });
});

byId("btn-import-source", function() {
    const select = document.getElementById("import-source");
    if (!select || !select.value) {
        sendCmd({ cmd: "import_scan" });
        return;
    }
    sendCmd({ cmd: "import_run", kind: select.value, kinds: "bookmarks,history" });
});

byId("btn-import-html", function() {
    sendCmd({ cmd: "import_bookmarks_html" });
});

byId("btn-import-csv", function() {
    sendCmd({ cmd: "import_passwords_csv" });
});

byId("btn-default-browser", function() {
    sendCmd({ cmd: "set_default_browser" });
});

window.__onyxImportSources = function(list) {
    const select = document.getElementById("import-source");
    if (!select) return;
    select.innerHTML = "";
    if (!list || !list.length) {
        const option = document.createElement("option");
        option.value = "";
        option.textContent = "Профили не найдены";
        select.appendChild(option);
        return;
    }
    list.forEach(function(source) {
        const option = document.createElement("option");
        option.value = source.id;
        option.textContent = source.name + " · закладки " + source.bookmarks + " · история " + source.history;
        select.appendChild(option);
    });
};

byId("btn-check-update", function() {
    const el = document.getElementById("about-status");
    if (el) el.textContent = "Проверка обновлений...";
    sendCmd({ cmd: "check_update" });
});

byId("btn-apply-update", function() {
    sendCmd({ cmd: "apply_update" });
});

function renderUpdateStatus() {
    const el = document.getElementById("about-status");
    if (!el || !STATE) return;
    let text = STATE.update_status || "Проверка обновлений...";
    if (STATE.update_ready && STATE.update_version) {
        text = "Готово к установке: v" + STATE.update_version;
    }
    el.textContent = text;
}

byId("btn-clear-history", function() {
    sendCmd({ cmd: "clear_history" });
});

byId("btn-clear-wallpaper", function() {
    CFG.home_wallpaper = "";
    sendCmd({ cmd: "clear_wallpaper" });
});

window.addEventListener("keydown", function(e) {
    if (e.key === "Escape") {
        sendCmd({ cmd: "hotkey", action: "escape" });
        return;
    }
    if (e.key === "F11") {
        e.preventDefault();
        sendCmd({ cmd: "hotkey", action: "toggle_zen" });
        return;
    }
    if (e.ctrlKey && !e.altKey) {
        const k = e.key.toLowerCase();
        if ((k === "k" || e.code === "Space") && !e.shiftKey) {
            e.preventDefault();
            openSpotlight();
        } else if (k === "t" && !e.shiftKey) {
            e.preventDefault();
            sendCmd({ cmd: "new_tab", url: "onyx://home" });
        } else if (k === "w" && !e.shiftKey) {
            e.preventDefault();
            sendCmd({ cmd: "close_tab" });
        } else if (k === "l" && !e.shiftKey) {
            e.preventDefault();
            sendCmd({ cmd: "hotkey", action: "focus_url" });
        }
    }
});

window.__onyxSetWallpaper = function(url) {
    const wp = document.getElementById("home-wallpaper");
    if (!wp) return;
    if (url && url.length > 0) {
        wp.style.backgroundImage = "url(" + JSON.stringify(url) + ")";
    } else {
        wp.style.backgroundImage = "none";
    }
};

const ENGINE_ICONS = {
    google: '<svg viewBox="0 0 48 48"><path fill="#EA4335" d="M24 9.5c3.54 0 6.71 1.22 9.21 3.6l6.85-6.85C35.9 2.38 30.47 0 24 0 14.62 0 6.51 5.38 2.56 13.22l7.98 6.19C12.43 13.72 17.74 9.5 24 9.5z"/><path fill="#4285F4" d="M46.98 24.55c0-1.57-.15-3.09-.38-4.55H24v9.02h12.94c-.58 2.96-2.26 5.48-4.78 7.18l7.73 6c4.51-4.18 7.09-10.36 7.09-17.65z"/><path fill="#FBBC05" d="M10.53 28.59c-.48-1.45-.76-2.99-.76-4.59s.27-3.14.76-4.59l-7.98-6.19C.92 16.46 0 20.12 0 24c0 3.88.92 7.54 2.56 10.78l7.97-6.19z"/><path fill="#34A853" d="M24 48c6.48 0 11.93-2.13 15.89-5.81l-7.73-6c-2.15 1.45-4.92 2.3-8.16 2.3-6.26 0-11.57-4.22-13.47-9.91l-7.98 6.19C6.51 42.62 14.62 48 24 48z"/></svg>',
    yandex: '<svg viewBox="0 0 24 24"><rect width="24" height="24" rx="7" fill="#FC3F1D"/><path fill="#FFFFFF" d="M13.9 6h-2.1c-2.1 0-3.4 1.2-3.4 3.1 0 1.5.6 2.3 1.9 3.2L7.9 18h2.3l2-4.3 1.6 1V18h1.9V6h-.2zm-1.7 6.2c-.9 0-1.5-.6-1.5-1.7s.6-1.8 1.5-1.8h.6v3.5h-.6z"/></svg>',
    duckduckgo: '<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="11" fill="#DE5833"/><path fill="#FFFFFF" d="M8.4 7.6h7.2v6.1a3.6 3.6 0 0 1-7.2 0V7.6z"/><circle cx="10.4" cy="11" r="1" fill="#2D2D2D"/><circle cx="13.6" cy="11" r="1" fill="#2D2D2D"/></svg>',
    brave: '<svg viewBox="0 0 24 24"><path fill="#FB542B" d="M12 2.5l7.6 3.7-.9 9.1L12 21.5l-6.7-6.2-.9-9.1z"/><path fill="#FFFFFF" d="M12 7.2l2.6 1.6-.6 3.2-2 2.2-2-2.2-.6-3.2z"/></svg>',
    bing: '<svg viewBox="0 0 24 24"><path fill="#008373" d="M5.2 3l5.1 2v9.6l4-1.9 3.3 2-7.3 4.1-5.1-3V3z"/><path fill="#00B7C3" d="M10.3 8.6l4.3 1.4 3.1 1.8-3.4 2-2.1-1.1z"/></svg>'
};

function currentEngine() {
    const code = CFG.search_engine || "duckduckgo";
    return ENGINE_ICONS[code] ? code : "custom";
}

function currentEngineName() {
    const code = currentEngine();
    if (CFG.language === "en") {
        if (code === "yandex") return "Yandex";
        if (code === "duckduckgo") return "DuckDuckGo";
        if (code === "google") return "Google";
        if (code === "brave") return "Brave";
        if (code === "bing") return "Bing";
        return "custom search";
    }
    if (code === "yandex") return "Яндексе";
    if (code === "duckduckgo") return "DuckDuckGo";
    if (code === "google") return "Google";
    if (code === "brave") return "Brave";
    if (code === "bing") return "Bing";
    return "своём поиске";
}

const ENGINE_CLEAN = {};

function stripWhiteBackground(source) {
    return new Promise(function(resolve) {
        const img = new Image();
        img.onload = function() {
            try {
                const canvas = document.createElement("canvas");
                canvas.width = img.naturalWidth || img.width;
                canvas.height = img.naturalHeight || img.height;
                const ctx = canvas.getContext("2d", { willReadFrequently: true });
                ctx.drawImage(img, 0, 0);
                const frame = ctx.getImageData(0, 0, canvas.width, canvas.height);
                const data = frame.data;
                let hasAlpha = false;
                for (let i = 3; i < data.length; i += 4) {
                    if (data[i] < 250) { hasAlpha = true; break; }
                }
                if (hasAlpha) {
                    resolve(source);
                    return;
                }
                for (let i = 0; i < data.length; i += 4) {
                    const r = data[i];
                    const g = data[i + 1];
                    const b = data[i + 2];
                    const min = Math.min(r, g, b);
                    let alpha = Math.round((255 - min) * 1.45);
                    if (alpha > 255) alpha = 255;
                    if (alpha <= 6) {
                        data[i + 3] = 0;
                        continue;
                    }
                    const af = alpha / 255;
                    data[i] = Math.min(255, Math.max(0, Math.round((r - 255 * (1 - af)) / af)));
                    data[i + 1] = Math.min(255, Math.max(0, Math.round((g - 255 * (1 - af)) / af)));
                    data[i + 2] = Math.min(255, Math.max(0, Math.round((b - 255 * (1 - af)) / af)));
                    data[i + 3] = alpha;
                }
                ctx.putImageData(frame, 0, 0);
                resolve(canvas.toDataURL("image/png"));
            } catch (_) {
                resolve(source);
            }
        };
        img.onerror = function() { resolve(source); };
        img.src = source;
    });
}

function prepareEngineImages() {
    const tasks = Object.keys(ENGINE_IMAGES).map(function(key) {
        return stripWhiteBackground(ENGINE_IMAGES[key]).then(function(clean) {
            ENGINE_CLEAN[key] = clean;
        });
    });
    Promise.all(tasks).then(function() {
        applyHomeChrome();
    });
}

function updateHomeClock() {
    const el = document.getElementById("home-clock");
    if (!el) return;
    const now = new Date();
    const use12 = CFG.clock_format === "12";
    const h24 = now.getHours();
    const hours = String(use12 ? (h24 % 12 || 12) : h24).padStart(2, "0");
    const minutes = String(now.getMinutes()).padStart(2, "0");
    let text = hours + ":" + minutes;
    if (CFG.clock_seconds) text += ":" + String(now.getSeconds()).padStart(2, "0");
    if (use12) text += h24 < 12 ? " AM" : " PM";
    el.textContent = text;
    const dateEl = document.getElementById("home-date");
    if (dateEl) {
        const locale = CFG.language === "en" ? "en-US" : "ru-RU";
        dateEl.textContent = now.toLocaleDateString(locale, { weekday: "long", day: "numeric", month: "long" });
    }
}

setInterval(updateHomeClock, 1000);
updateHomeClock();

function applyHomeChrome() {
    const badge = document.getElementById("engine-badge");
    const input = document.getElementById("home-search-input");

    const code = currentEngine();
    if (badge) {
        const picture = ENGINE_CLEAN[code] || ENGINE_IMAGES[code];
        if (picture) {
            badge.innerHTML = '<img src="' + picture + '" alt="" />';
        } else {
            badge.innerHTML = ENGINE_ICONS[code] || '<svg viewBox="0 0 24 24" style="stroke:#86868B;fill:none;stroke-width:1.5;"><circle cx="11" cy="11" r="7"/><path d="M20 20l-3.8-3.8"/></svg>';
        }
    }
    if (input) {
        input.placeholder = CFG.language === "en"
            ? "Search with " + currentEngineName() + " or type a URL"
            : "Найдите в " + currentEngineName() + " или введите адрес";
    }
    const clock = document.getElementById("home-clock");
    if (clock) {
        clock.style.display = CFG.show_home_brand === false ? "none" : "block";
        clock.classList.toggle("font-serif", CFG.clock_font === "serif");
        clock.classList.toggle("font-mono", CFG.clock_font === "mono");
        clock.style.fontSize = String(CFG.clock_size || 46) + "px";
    }
    const widgets = document.getElementById("home-widgets");
    if (widgets) {
        widgets.style.display = CFG.show_widgets === false ? "none" : "flex";
    }
    updateHomeClock();
}

const ACCENTS = ["#0A84FF", "#BF5AF2", "#FF375F", "#FF9F0A", "#30D158", "#64D2FF"];

function renderSwatches() {
    const box = document.getElementById("accent-swatches");
    if (!box) return;
    box.innerHTML = "";
    ACCENTS.forEach(function(color) {
        const el = document.createElement("div");
        el.className = "swatch" + ((CFG.accent_color || "#0A84FF").toLowerCase() === color.toLowerCase() ? " active" : "");
        el.style.background = color;
        el.addEventListener("click", function() {
            CFG.accent_color = color;
            document.documentElement.style.setProperty("--accent", color);
            sendCmd({ cmd: "update_config", config: CFG });
            renderSwatches();
        });
        box.appendChild(el);
    });
}

function togglePersonalize(open) {
    const panel = document.getElementById("personalize-panel");
    const fab = document.getElementById("personalize-fab");
    if (!panel) return;
    const next = (open === undefined) ? !panel.classList.contains("open") : open;
    panel.classList.toggle("open", next);
    if (fab) fab.style.display = next ? "none" : "flex";
}

function bindPersonalize() {
    const fab = document.getElementById("personalize-fab");
    if (!fab) return;
    fab.style.display = "flex";
    fab.addEventListener("click", function() { togglePersonalize(true); });
    const close = document.getElementById("personalize-close");
    if (close) close.addEventListener("click", function() { togglePersonalize(false); });
    const pick = document.getElementById("p-wallpaper-pick");
    if (pick) pick.addEventListener("click", function() { sendCmd({ cmd: "pick_wallpaper" }); });
    const clear = document.getElementById("p-wallpaper-clear");
    if (clear) clear.addEventListener("click", function() {
        CFG.home_wallpaper = "";
        sendCmd({ cmd: "clear_wallpaper" });
    });
    const brandToggle = document.getElementById("p-show-brand");
    if (brandToggle) {
        brandToggle.checked = CFG.show_home_brand !== false;
        brandToggle.addEventListener("change", function() {
            CFG.show_home_brand = this.checked;
            applyHomeChrome();
            sendCmd({ cmd: "update_config", config: CFG });
        });
    }
    const tilesToggle = document.getElementById("p-show-tiles");
    if (tilesToggle) {
        tilesToggle.checked = CFG.show_tiles !== false;
        tilesToggle.addEventListener("change", function() {
            CFG.show_tiles = this.checked;
            renderHome();
            sendCmd({ cmd: "update_config", config: CFG });
        });
    }
    const clockFont = document.getElementById("p-clock-font");
    if (clockFont) {
        clockFont.value = CFG.clock_font || "sans";
        clockFont.addEventListener("change", function() {
            CFG.clock_font = this.value;
            applyHomeChrome();
            sendCmd({ cmd: "update_config", config: CFG });
        });
    }
    const clockSize = document.getElementById("p-clock-size");
    if (clockSize) {
        clockSize.value = String(CFG.clock_size || 46);
        clockSize.addEventListener("change", function() {
            CFG.clock_size = parseInt(this.value, 10) || 46;
            applyHomeChrome();
            sendCmd({ cmd: "update_config", config: CFG });
        });
    }
    const clockFormat = document.getElementById("p-clock-format");
    if (clockFormat) {
        clockFormat.value = CFG.clock_format || "24";
        clockFormat.addEventListener("change", function() {
            CFG.clock_format = this.value;
            applyHomeChrome();
            sendCmd({ cmd: "update_config", config: CFG });
        });
    }
    const clockSeconds = document.getElementById("p-clock-seconds");
    if (clockSeconds) {
        clockSeconds.checked = !!CFG.clock_seconds;
        clockSeconds.addEventListener("change", function() {
            CFG.clock_seconds = this.checked;
            applyHomeChrome();
            sendCmd({ cmd: "update_config", config: CFG });
        });
    }
    const widgets = document.getElementById("p-widgets");
    if (widgets) {
        widgets.checked = CFG.show_widgets !== false;
        widgets.addEventListener("change", function() {
            CFG.show_widgets = this.checked;
            applyHomeChrome();
            sendCmd({ cmd: "update_config", config: CFG });
        });
    }
    const rows = document.getElementById("p-tiles-rows");
    if (rows) {
        rows.value = String(CFG.tiles_rows || 1);
        rows.addEventListener("change", function() {
            CFG.tiles_rows = parseInt(this.value, 10) || 1;
            renderHome();
            sendCmd({ cmd: "update_config", config: CFG });
        });
    }
    const more = document.getElementById("p-open-settings");
    if (more) more.addEventListener("click", function() {
        sendCmd({ cmd: "navigate", url: "onyx://settings" });
    });
    renderSwatches();
}

function initPage() {
    applyGlassMode();
    const wp = document.getElementById("home-wallpaper");
    if (PAGE_MODE === "settings" || PAGE_MODE === "extensions") {
        if (wp) wp.style.display = "none";
        document.title = PAGE_MODE === "extensions" ? "Расширения" : "Настройки";
        document.getElementById("view-settings").style.display = "block";
        populateSettingsForm();
        attachAutoSaveListeners();
        if (PAGE_MODE === "extensions") {
            switchSettingsSection("sec-extensions");
        }
        sendCmd({ cmd: "import_scan" });
    } else if (PAGE_MODE === "history") {
        if (wp) wp.style.display = "none";
        document.title = "Журнал";
        document.getElementById("view-history").style.display = "block";
        renderHistory();
    } else {
        document.title = "Новая вкладка";
        document.getElementById("view-home").style.display = "block";
        applyHomeChrome();
        prepareEngineImages();
        bindPersonalize();
        renderHome();
        attachHomeSearch();
        sendCmd({ cmd: "request_wallpaper" });
    }
    translateDom();
}

initPage();
</script>
</body>
</html>"####;

    template
        .replace("__PAGE_MODE__", mode)
        .replace("__INITIAL_CONFIG__", &cfg_json)
        .replace("__INITIAL_STATE__", state_json)
        .replace("__DICT__", &dict_json())
        .replace("__APP_VERSION__", env!("CARGO_PKG_VERSION"))
        .replace("__ENGINE_ICONS__", &engine_images_json())
}

pub fn build_dropdown_html() -> String {
    r####"<!DOCTYPE html>
<html lang="ru">
<head>
<meta charset="UTF-8">
<title>Onyx Suggestions</title>
<style>
* {
    box-sizing: border-box;
    margin: 0;
    padding: 0;
    user-select: none;
    -webkit-tap-highlight-color: transparent;
    font-family: -apple-system, BlinkMacSystemFont, "SF Pro Text", "SF Pro Display", "Inter", "Segoe UI", sans-serif;
}
input, textarea {
    user-select: text;
}
html, body {
    width: 100%;
    height: 100%;
    overflow: hidden;
    background: transparent;
}
#panel {
    position: absolute;
    inset: 0;
    padding: 8px;
    border-radius: 18px;
    background:
        linear-gradient(135deg, rgba(255, 255, 255, 0.10) 0%, rgba(255, 255, 255, 0.04) 45%, rgba(255, 255, 255, 0.015) 100%),
        rgba(26, 26, 30, 0.97);
    border: 1px solid rgba(255, 255, 255, 0.16);
    box-shadow:
        inset 0 1px 0.5px rgba(255, 255, 255, 0.34),
        inset 0 -1px 1.5px 0 rgba(255, 255, 255, 0.08),
        0 18px 40px -8px rgba(0, 0, 0, 0.95);
    display: flex;
    flex-direction: column;
    gap: 1px;
}
.row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    height: 38px;
    padding: 0 12px;
    border-radius: 12px;
    cursor: pointer;
    transition: background 0.16s cubic-bezier(0.22, 1, 0.36, 1);
}
.row:hover {
    background: rgba(255, 255, 255, 0.09);
}
.row:active {
    background: rgba(255, 255, 255, 0.14);
}
.left {
    display: flex;
    align-items: center;
    gap: 10px;
    overflow: hidden;
}
.left svg {
    width: 14px;
    height: 14px;
    stroke: #86868B;
    fill: none;
    stroke-width: 1.5;
    flex-shrink: 0;
}
.left img {
    width: 15px;
    height: 15px;
    border-radius: 4px;
    flex-shrink: 0;
}
.text {
    color: #F5F5F7;
    font-size: 13px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
}
.tag {
    color: #86868B;
    font-size: 11px;
    flex-shrink: 0;
}
</style>
</head>
<body>
<div id="panel"></div>
<script>
function post(payload) {
    try {
        if (window.ipc && window.ipc.postMessage) {
            window.ipc.postMessage(JSON.stringify(payload));
        }
    } catch (_) {}
}

function hostOf(url) {
    try {
        return new URL(url).hostname;
    } catch (_) {
        return "";
    }
}

function iconHtml(item) {
    const host = hostOf(item.target || "");
    if (host) {
        return '<img src="https://icons.duckduckgo.com/ip3/' + encodeURIComponent(host) + '.ico" onerror="this.style.display=\'none\'" />';
    }
    return '<svg viewBox="0 0 24 24"><circle cx="11" cy="11" r="7"/><path d="M20 20l-3.8-3.8"/></svg>';
}

window.__onyxSetItems = function(items) {
    const panel = document.getElementById("panel");
    panel.innerHTML = "";
    (items || []).forEach(function(item) {
        const row = document.createElement("div");
        row.className = "row";
        row.innerHTML = '<div class="left">' + iconHtml(item) + '<span class="text"></span></div><span class="tag"></span>';
        row.querySelector(".text").textContent = item.label || "";
        row.querySelector(".tag").textContent = item.tag || "";
        row.addEventListener("mousedown", function(e) {
            e.preventDefault();
            post({
                cmd: "omni_pick",
                kind: item.kind || "url",
                target: item.target || "",
                tab_id: item.tab_id || 0
            });
        });
        panel.appendChild(row);
    });
};

post({ cmd: "dropdown_ready" });
</script>
</body>
</html>"####.to_string()
}

pub fn build_menu_html(config: &AppConfig) -> String {
    let en = config.language == "en";
    let labels: &[(&str, &str)] = if en {
        &[
            ("__L_PROFILE__", "Local profile"),
            ("__L_PROFILE_SUB__", "Data stays on this device"),
            ("__L_NEW_TAB__", "New tab"),
            ("__L_HISTORY__", "History"),
            ("__L_BOOKMARKS__", "Bookmarks"),
            ("__L_DOWNLOADS__", "Downloads"),
            ("__L_EXTENSIONS__", "Extensions"),
            ("__L_ZOOM__", "Zoom"),
            ("__L_SETTINGS__", "Settings"),
            ("__L_FULLSCREEN__", "Toggle maximize"),
            ("__L_QUIT__", "Exit"),
        ]
    } else {
        &[
            ("__L_PROFILE__", "Локальный профиль"),
            ("__L_PROFILE_SUB__", "Данные хранятся на устройстве"),
            ("__L_NEW_TAB__", "Новая вкладка"),
            ("__L_HISTORY__", "Журнал"),
            ("__L_BOOKMARKS__", "Закладки"),
            ("__L_DOWNLOADS__", "Загрузки"),
            ("__L_EXTENSIONS__", "Расширения"),
            ("__L_ZOOM__", "Масштаб"),
            ("__L_SETTINGS__", "Настройки"),
            ("__L_FULLSCREEN__", "Развернуть окно"),
            ("__L_QUIT__", "Выход"),
        ]
    };

    let html = r####"<!DOCTYPE html>
<html lang="ru">
<head>
<meta charset="UTF-8">
<title>Onyx Menu</title>
<style>
* {
    box-sizing: border-box;
    margin: 0;
    padding: 0;
    user-select: none;
    -webkit-tap-highlight-color: transparent;
    font-family: -apple-system, BlinkMacSystemFont, "SF Pro Text", "SF Pro Display", "Inter", "Segoe UI", sans-serif;
}
input, textarea {
    user-select: text;
}
html, body {
    width: 100%;
    height: 100%;
    overflow: hidden;
    background: transparent;
}
#menu {
    position: absolute;
    inset: 0;
    padding: 8px;
    border-radius: 20px;
    background:
        linear-gradient(135deg, rgba(255, 255, 255, 0.09) 0%, rgba(255, 255, 255, 0.035) 45%, rgba(255, 255, 255, 0.012) 100%),
        rgba(22, 22, 26, 0.97);
    border: 1px solid rgba(255, 255, 255, 0.14);
    box-shadow:
        inset 0 1px 0.5px rgba(255, 255, 255, 0.28),
        0 20px 44px -10px rgba(0, 0, 0, 0.95);
    display: flex;
    flex-direction: column;
}
.head {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 8px 10px 12px 10px;
}
.avatar {
    width: 32px;
    height: 32px;
    border-radius: 50%;
    background: linear-gradient(180deg, rgba(255, 255, 255, 0.22), rgba(255, 255, 255, 0.08));
    border: 1px solid rgba(255, 255, 255, 0.18);
    display: flex;
    align-items: center;
    justify-content: center;
    color: #F5F5F7;
}
.avatar svg {
    width: 16px;
    height: 16px;
    stroke: currentColor;
    fill: none;
    stroke-width: 1.5;
}
.head-text {
    display: flex;
    flex-direction: column;
    gap: 2px;
}
.head-title {
    font-size: 13px;
    font-weight: 600;
    color: #F5F5F7;
}
.head-sub {
    font-size: 11px;
    color: #86868B;
}
.sep {
    height: 1px;
    margin: 6px 10px;
    background: rgba(255, 255, 255, 0.08);
}
.row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    height: 34px;
    padding: 0 10px;
    border-radius: 10px;
    cursor: pointer;
    color: #F5F5F7;
    font-size: 13px;
    transition: background 0.18s cubic-bezier(0.22, 1, 0.36, 1);
}
.row:hover {
    background: rgba(255, 255, 255, 0.08);
}
.row:active {
    background: rgba(255, 255, 255, 0.13);
}
.sc {
    font-size: 11px;
    color: #86868B;
}
.zoom {
    display: flex;
    align-items: center;
    gap: 6px;
}
.zbtn {
    width: 24px;
    height: 24px;
    border: 1px solid rgba(255, 255, 255, 0.12);
    border-radius: 8px;
    background: rgba(255, 255, 255, 0.05);
    color: #F5F5F7;
    font-size: 14px;
    line-height: 1;
    cursor: pointer;
    display: flex;
    align-items: center;
    justify-content: center;
    transition: background 0.18s cubic-bezier(0.22, 1, 0.36, 1);
}
.zbtn:hover {
    background: rgba(255, 255, 255, 0.12);
}
.zval {
    min-width: 42px;
    text-align: center;
    font-size: 12px;
    color: #F5F5F7;
}
</style>
</head>
<body>
<div id="menu">
    <div class="head">
        <div class="avatar"><svg viewBox="0 0 24 24"><circle cx="12" cy="8" r="4"/><path d="M4 21c0-4 3.6-6.5 8-6.5s8 2.5 8 6.5"/></svg></div>
        <div class="head-text">
            <div class="head-title">__L_PROFILE__</div>
            <div class="head-sub">__L_PROFILE_SUB__</div>
        </div>
    </div>
    <div class="sep"></div>
    <div class="row" data-action="new_tab"><span>__L_NEW_TAB__</span><span class="sc">Ctrl+T</span></div>
    <div class="row" data-action="history"><span>__L_HISTORY__</span></div>
    <div class="row" data-action="bookmarks"><span>__L_BOOKMARKS__</span></div>
    <div class="row" data-action="downloads"><span>__L_DOWNLOADS__</span><span class="sc">Ctrl+J</span></div>
    <div class="row" data-action="extensions"><span>__L_EXTENSIONS__</span><span class="sc">Ctrl+Shift+F</span></div>
    <div class="sep"></div>
    <div class="row">
        <span>__L_ZOOM__</span>
        <div class="zoom">
            <button class="zbtn" data-action="zoom_out">−</button>
            <span class="zval">__ZOOM_PCT__%</span>
            <button class="zbtn" data-action="zoom_in">+</button>
            <button class="zbtn" data-action="maximize" title="__L_FULLSCREEN__">
                <svg viewBox="0 0 24 24" style="width:12px;height:12px;stroke:currentColor;fill:none;stroke-width:1.6;"><path d="M8 3H5a2 2 0 0 0-2 2v3M16 3h3a2 2 0 0 1 2 2v3M21 16v3a2 2 0 0 1-2 2h-3M8 21H5a2 2 0 0 1-2-2v-3"/></svg>
            </button>
        </div>
    </div>
    <div class="sep"></div>
    <div class="row" data-action="settings"><span>__L_SETTINGS__</span><span class="sc">Ctrl+,</span></div>
    <div class="sep"></div>
    <div class="row" data-action="quit"><span>__L_QUIT__</span><span class="sc">Ctrl+Shift+Q</span></div>
</div>
<script>
document.addEventListener("keydown", function(e) {
    if (e.key === "Escape") {
        try {
            if (window.ipc && window.ipc.postMessage) {
                window.ipc.postMessage(JSON.stringify({ cmd: "menu_close" }));
            }
        } catch (_) {}
    }
});

document.querySelectorAll("[data-action]").forEach(function(el) {
    el.addEventListener("mousedown", function(e) {
        e.preventDefault();
        e.stopPropagation();
        try {
            if (window.ipc && window.ipc.postMessage) {
                window.ipc.postMessage(JSON.stringify({ cmd: "menu_action", action: el.getAttribute("data-action") }));
            }
        } catch (_) {}
    });
});
</script>
</body>
</html>"####;

    let mut out = html.to_string();
    for (token, value) in labels {
        out = out.replace(token, value);
    }
    out.replace("__ZOOM_PCT__", &config.default_zoom_percent.to_string())
}

pub fn build_toast_html(text: &str) -> String {
    let html = r####"<!DOCTYPE html>
<html lang="ru">
<head>
<meta charset="UTF-8">
<title>Onyx Toast</title>
<style>
* {
    box-sizing: border-box;
    margin: 0;
    padding: 0;
    font-family: -apple-system, BlinkMacSystemFont, "SF Pro Text", "SF Pro Display", "Inter", "Segoe UI", sans-serif;
}
html, body {
    width: 100%;
    height: 100%;
    overflow: hidden;
    background: transparent;
}
#toast {
    position: absolute;
    left: 8px;
    right: 8px;
    bottom: 8px;
    min-height: 42px;
    padding: 10px 16px;
    border-radius: 14px;
    background:
        linear-gradient(135deg, rgba(255, 255, 255, 0.10) 0%, rgba(255, 255, 255, 0.04) 45%, rgba(255, 255, 255, 0.015) 100%),
        rgba(24, 24, 28, 0.97);
    border: 1px solid rgba(255, 255, 255, 0.14);
    box-shadow:
        inset 0 1px 0.5px rgba(255, 255, 255, 0.28),
        0 16px 36px -10px rgba(0, 0, 0, 0.95);
    color: #F5F5F7;
    font-size: 12.5px;
    line-height: 1.35;
    display: flex;
    align-items: center;
    gap: 10px;
    animation: toastIn 0.30s cubic-bezier(0.22, 1, 0.36, 1);
}
#toast.out {
    animation: toastOut 0.26s cubic-bezier(0.22, 1, 0.36, 1) forwards;
}
.dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: #0A84FF;
    box-shadow: 0 0 8px rgba(10, 132, 255, 0.7);
    flex-shrink: 0;
}
@keyframes toastIn {
    from { opacity: 0; transform: translateY(10px) scale(0.98); }
    to { opacity: 1; transform: translateY(0) scale(1); }
}
@keyframes toastOut {
    from { opacity: 1; transform: translateY(0) scale(1); }
    to { opacity: 0; transform: translateY(6px) scale(0.99); }
}
</style>
</head>
<body>
<div id="toast"><span class="dot"></span><span id="text"></span></div>
<script>
document.getElementById("text").textContent = __TOAST_TEXT__;
setTimeout(function() {
    const el = document.getElementById("toast");
    if (el) el.classList.add("out");
}, 2100);
</script>
</body>
</html>"####;
    html.replace("__TOAST_TEXT__", &serde_json::to_string(text).unwrap_or_else(|_| "\"\"".to_string()))
}

pub fn build_download_html(name: &str, size_text: &str) -> String {
    let html = r####"<!DOCTYPE html>
<html lang="ru">
<head>
<meta charset="UTF-8">
<title>Onyx Download</title>
<style>
* {
    box-sizing: border-box;
    margin: 0;
    padding: 0;
    user-select: none;
    -webkit-tap-highlight-color: transparent;
    font-family: -apple-system, BlinkMacSystemFont, "SF Pro Text", "SF Pro Display", "Inter", "Segoe UI", sans-serif;
}
input, textarea {
    user-select: text;
}
html, body {
    width: 100%;
    height: 100%;
    overflow: hidden;
    background: transparent;
}
#card {
    position: absolute;
    left: 8px;
    right: 8px;
    top: 8px;
    bottom: 8px;
    border-radius: 16px;
    background:
        linear-gradient(135deg, rgba(255, 255, 255, 0.09) 0%, rgba(255, 255, 255, 0.035) 45%, rgba(255, 255, 255, 0.012) 100%),
        rgba(20, 20, 24, 0.98);
    border: 1px solid rgba(255, 255, 255, 0.14);
    box-shadow: inset 0 1px 0.5px rgba(255, 255, 255, 0.28), 0 18px 40px -10px rgba(0, 0, 0, 0.95);
    padding: 12px 14px;
    display: flex;
    flex-direction: column;
    animation: cardIn 0.26s cubic-bezier(0.22, 1, 0.36, 1);
}
@keyframes cardIn {
    from { opacity: 0; transform: translateY(10px); }
    to { opacity: 1; transform: translateY(0); }
}
.head {
    display: flex;
    align-items: center;
    gap: 12px;
}
.file-icon {
    width: 34px;
    height: 40px;
    border-radius: 5px;
    background: #E8E8EC;
    position: relative;
    flex-shrink: 0;
}
.file-icon::after {
    content: "";
    position: absolute;
    right: 0;
    top: 0;
    width: 12px;
    height: 12px;
    background: rgba(0, 0, 0, 0.22);
    clip-path: polygon(100% 0, 0 0, 100% 100%);
}
.meta {
    flex: 1;
    overflow: hidden;
    display: flex;
    flex-direction: column;
    gap: 3px;
}
.name {
    font-size: 13px;
    color: #F5F5F7;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
}
.state {
    font-size: 11.5px;
    color: #86868B;
}
.state b {
    color: #7BD88F;
    font-weight: 500;
}
.folder {
    width: 30px;
    height: 30px;
    border-radius: 8px;
    border: 1px solid rgba(255, 255, 255, 0.10);
    background: rgba(255, 255, 255, 0.04);
    color: #F5F5F7;
    display: flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    flex-shrink: 0;
    transition: background 0.2s cubic-bezier(0.22, 1, 0.36, 1);
}
.folder:hover {
    background: rgba(255, 255, 255, 0.12);
}
.folder svg {
    width: 15px;
    height: 15px;
    stroke: currentColor;
    fill: none;
    stroke-width: 1.5;
}
.sep {
    height: 1px;
    background: rgba(255, 255, 255, 0.08);
    margin: 10px 0 8px 0;
}
.all {
    font-size: 12px;
    color: #F5F5F7;
    cursor: pointer;
    padding: 4px 2px;
    border-radius: 6px;
}
.all:hover {
    color: #FFFFFF;
}
</style>
</head>
<body>
<div id="card">
    <div class="head">
        <div class="file-icon"></div>
        <div class="meta">
            <div class="name" id="name"></div>
            <div class="state"><b>Завершена</b> — <span id="size"></span></div>
        </div>
        <button class="folder" id="folder" title="Открыть папку">
            <svg viewBox="0 0 24 24"><path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/></svg>
        </button>
    </div>
    <div class="sep"></div>
    <div class="all" id="all">Показать все загрузки</div>
</div>
<script>
function post(payload) {
    try {
        if (window.ipc && window.ipc.postMessage) {
            window.ipc.postMessage(JSON.stringify(payload));
        }
    } catch (_) {}
}
document.getElementById("name").textContent = __DL_NAME__;
document.getElementById("size").textContent = __DL_SIZE__;
document.getElementById("folder").addEventListener("click", function() { post({ cmd: "open_downloads" }); });
document.getElementById("all").addEventListener("click", function() { post({ cmd: "open_downloads" }); });
</script>
</body>
</html>"####;
    let mut out = html.to_string();
    out = out.replace("__DL_NAME__", &serde_json::to_string(name).unwrap_or_else(|_| "\"\"".to_string()));
    out = out.replace("__DL_SIZE__", &serde_json::to_string(size_text).unwrap_or_else(|_| "\"\"".to_string()));
    out
}

pub fn build_error_page(target_url: &str, language: &str) -> String {
    let en = language == "en";
    let title = if en { "This page could not be loaded" } else { "Не удалось загрузить страницу" };
    let subtitle = if en {
        "The site did not respond in time or the connection is unavailable."
    } else {
        "Сайт не ответил вовремя или соединение недоступно."
    };
    let heading = if en { "How to fix it" } else { "Как это исправить" };
    let tip1 = if en {
        "Check the cable, Wi-Fi or mobile connection."
    } else {
        "Проверьте кабель, Wi-Fi или мобильный интернет."
    };
    let tip2 = if en {
        "If the network uses a firewall or proxy, make sure Onyx is allowed."
    } else {
        "Если сеть защищена экраном или прокси-сервером, убедитесь, что Onyx разрешен выход в интернет."
    };
    let tip3 = if en {
        "The site may be temporarily unavailable. Try again later."
    } else {
        "Возможно, сайт временно недоступен. Повторите попытку позже."
    };
    let retry = if en { "Try again" } else { "Попробовать снова" };

    let html = r####"<!DOCTYPE html>
<html lang="ru">
<head>
<meta charset="UTF-8">
<title>__TITLE__</title>
<style>
* {
    box-sizing: border-box;
    margin: 0;
    padding: 0;
    font-family: -apple-system, BlinkMacSystemFont, "SF Pro Text", "SF Pro Display", "Inter", "Segoe UI", sans-serif;
}
html, body {
    width: 100%;
    min-height: 100vh;
    background: #000000;
    color: #F5F5F7;
    -webkit-font-smoothing: antialiased;
}
.wrap {
    max-width: 620px;
    margin: 0 auto;
    padding: 14vh 32px 64px 32px;
}
.icon {
    width: 44px;
    height: 44px;
    border-radius: 12px;
    border: 1px solid rgba(255, 255, 255, 0.14);
    background: rgba(255, 255, 255, 0.05);
    display: flex;
    align-items: center;
    justify-content: center;
    margin-bottom: 20px;
}
.icon svg {
    width: 22px;
    height: 22px;
    stroke: #86868B;
    fill: none;
    stroke-width: 1.5;
}
.title {
    font-size: 23px;
    font-weight: 600;
    letter-spacing: -0.01em;
    margin-bottom: 10px;
}
.sub {
    font-size: 13px;
    color: #86868B;
    line-height: 1.5;
    margin-bottom: 8px;
}
.host {
    font-size: 13px;
    color: #F5F5F7;
    margin-bottom: 28px;
    word-break: break-all;
}
.heading {
    font-size: 14px;
    font-weight: 600;
    margin-bottom: 12px;
}
.tips {
    font-size: 13px;
    color: #A1A1A6;
    line-height: 1.65;
    display: flex;
    flex-direction: column;
    gap: 9px;
    margin-bottom: 30px;
}
.btn {
    height: 34px;
    padding: 0 18px;
    border-radius: 999px;
    border: 1px solid rgba(255, 255, 255, 0.18);
    background: rgba(255, 255, 255, 0.08);
    color: #F5F5F7;
    font-size: 13px;
    font-weight: 500;
    cursor: pointer;
    transition: background 0.2s cubic-bezier(0.22, 1, 0.36, 1), transform 0.16s cubic-bezier(0.22, 1, 0.36, 1);
}
.btn:hover {
    background: rgba(255, 255, 255, 0.14);
}
.btn:active {
    transform: scale(0.97);
}
</style>
</head>
<body>
<div class="wrap">
    <div class="icon"><svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="9"/><path d="M12 8v5"/><path d="M12 16.5v.5"/></svg></div>
    <div class="title">__TITLE__</div>
    <div class="sub">__SUBTITLE__</div>
    <div class="host" id="host"></div>
    <div class="heading">__HEADING__</div>
    <div class="tips">
        <div>__TIP1__</div>
        <div>__TIP2__</div>
        <div>__TIP3__</div>
    </div>
    <button class="btn" id="retry">__RETRY__</button>
</div>
<script>
document.getElementById("host").textContent = __TARGET__;
document.getElementById("retry").addEventListener("click", function() {
    try {
        if (window.ipc && window.ipc.postMessage) {
            window.ipc.postMessage(JSON.stringify({ cmd: "reload_current" }));
        }
    } catch (_) {}
});
</script>
</body>
</html>"####;

    html.replace("__TITLE__", title)
        .replace("__SUBTITLE__", subtitle)
        .replace("__HEADING__", heading)
        .replace("__TIP1__", tip1)
        .replace("__TIP2__", tip2)
        .replace("__TIP3__", tip3)
        .replace("__RETRY__", retry)
        .replace("__TARGET__", &serde_json::to_string(target_url).unwrap_or_else(|_| "\"\"".to_string()))
}

pub fn build_spotlight_html(config: &AppConfig, state_json: &str) -> String {
    let en = config.language == "en";
    let placeholder = if en { "Search tabs, history, settings or the web" } else { "Поиск по вкладкам, истории, настройкам и сети" };
    let empty = if en { "Nothing found" } else { "Ничего не найдено" };
    let labels = serde_json::json!({
        "tab": if en { "Tab" } else { "Вкладка" },
        "history": if en { "History" } else { "История" },
        "command": if en { "Command" } else { "Команда" },
        "web": if en { "Go" } else { "Переход" },
        "settings": if en { "Settings" } else { "Настройки" },
        "extensions": if en { "Extensions" } else { "Расширения" },
        "downloads": if en { "Downloads" } else { "Загрузки" },
        "historyPage": if en { "Open history" } else { "Открыть журнал" },
        "zen": if en { "Zen mode" } else { "Режим Дзен" },
        "zoomReset": if en { "Reset zoom" } else { "Сбросить масштаб" },
        "clear": if en { "Clear cache and cookies" } else { "Очистить кэш и Cookie" },
        "newTab": if en { "New tab" } else { "Новая вкладка" }
    });

    let html = r####"<!DOCTYPE html>
<html lang="ru">
<head>
<meta charset="UTF-8">
<title>Spotlight</title>
<style>
* {
    box-sizing: border-box;
    margin: 0;
    padding: 0;
    user-select: none;
    -webkit-tap-highlight-color: transparent;
    font-family: -apple-system, BlinkMacSystemFont, "SF Pro Text", "SF Pro Display", "Inter", "Segoe UI", sans-serif;
}
html, body {
    width: 100%;
    height: 100%;
    overflow: hidden;
    background: rgba(0, 0, 0, 0.45);
    backdrop-filter: blur(6px);
    -webkit-backdrop-filter: blur(6px);
}
#card {
    position: absolute;
    left: 50%;
    top: 14vh;
    transform: translateX(-50%);
    width: min(620px, calc(100% - 64px));
    max-height: 66vh;
    border-radius: 18px;
    background:
        linear-gradient(135deg, rgba(255, 255, 255, 0.10) 0%, rgba(255, 255, 255, 0.04) 45%, rgba(255, 255, 255, 0.015) 100%),
        rgba(22, 22, 26, 0.98);
    border: 1px solid rgba(255, 255, 255, 0.16);
    box-shadow: inset 0 1px 0.5px rgba(255, 255, 255, 0.32), 0 30px 60px -12px rgba(0, 0, 0, 0.95);
    display: flex;
    flex-direction: column;
    overflow: hidden;
    animation: cardIn 0.2s cubic-bezier(0.22, 1, 0.36, 1);
}
@keyframes cardIn {
    from { opacity: 0; transform: translateX(-50%) translateY(-8px); }
    to { opacity: 1; transform: translateX(-50%) translateY(0); }
}
#head {
    display: flex;
    align-items: center;
    gap: 12px;
    height: 52px;
    padding: 0 18px;
    border-bottom: 1px solid rgba(255, 255, 255, 0.08);
    flex-shrink: 0;
}
#head svg {
    width: 17px;
    height: 17px;
    stroke: #86868B;
    fill: none;
    stroke-width: 1.5;
    flex-shrink: 0;
}
#query {
    flex: 1;
    height: 100%;
    background: transparent;
    border: none;
    outline: none;
    color: #F5F5F7;
    font-size: 15px;
}
#query::placeholder {
    color: #86868B;
}
#list {
    overflow-y: auto;
    padding: 6px;
    scrollbar-width: thin;
}
#list::-webkit-scrollbar {
    width: 6px;
}
#list::-webkit-scrollbar-track {
    background: transparent;
}
#list::-webkit-scrollbar-thumb {
    background: rgba(255, 255, 255, 0.18);
    border-radius: 999px;
}
.row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    height: 38px;
    padding: 0 12px;
    border-radius: 12px;
    cursor: pointer;
    color: #F5F5F7;
    font-size: 13px;
}
.row.active, .row:hover {
    background: rgba(255, 255, 255, 0.10);
}
.left {
    display: flex;
    align-items: center;
    gap: 10px;
    overflow: hidden;
}
.left img {
    width: 15px;
    height: 15px;
    border-radius: 4px;
}
.left svg {
    width: 14px;
    height: 14px;
    stroke: #86868B;
    fill: none;
    stroke-width: 1.5;
}
.text {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
}
.tag {
    font-size: 11px;
    color: #86868B;
    flex-shrink: 0;
}
.empty {
    padding: 20px;
    text-align: center;
    color: #86868B;
    font-size: 13px;
}
</style>
</head>
<body>
<div id="card">
    <div id="head">
        <svg viewBox="0 0 24 24"><circle cx="11" cy="11" r="7"/><path d="M20 20l-3.8-3.8"/></svg>
        <input id="query" type="text" autocomplete="off" spellcheck="false" placeholder="__PLACEHOLDER__" />
    </div>
    <div id="list"></div>
</div>
<script>
const LABELS = __LABELS__;
const STATE = __STATE__;
const EMPTY_TEXT = __EMPTY__;
const query = document.getElementById("query");
const list = document.getElementById("list");
let items = [];
let cursor = 0;

function post(payload) {
    try {
        if (window.ipc && window.ipc.postMessage) {
            window.ipc.postMessage(JSON.stringify(payload));
        }
    } catch (_) {}
}

function hostOf(url) {
    try {
        return new URL(url).hostname;
    } catch (_) {
        return "";
    }
}

function iconFor(url) {
    const host = hostOf(url);
    if (host) {
        return '<img src="https://icons.duckduckgo.com/ip3/' + encodeURIComponent(host) + '.ico" onerror="this.style.display=\'none\'" />';
    }
    return '<svg viewBox="0 0 24 24"><circle cx="11" cy="11" r="7"/><path d="M20 20l-3.8-3.8"/></svg>';
}

function baseItems() {
    const result = [];
    (STATE.tabs || []).forEach(function(t) {
        result.push({
            label: t.title || t.url,
            tag: LABELS.tab,
            icon: iconFor(t.url),
            pick: { kind: "tab", tab_id: t.id, target: t.url }
        });
    });
    (STATE.history || []).slice(0, 40).forEach(function(h) {
        result.push({
            label: h.title || h.url,
            tag: LABELS.history,
            icon: iconFor(h.url),
            pick: { kind: "url", target: h.url }
        });
    });
    const commands = [
        { label: LABELS.settings, target: "onyx://settings" },
        { label: LABELS.extensions, target: "onyx://extensions" },
        { label: LABELS.historyPage, target: "onyx://history" }
    ];
    commands.forEach(function(c) {
        result.push({ label: c.label, tag: LABELS.command, icon: null, pick: { kind: "url", target: c.target } });
    });
    result.push({ label: LABELS.downloads, tag: LABELS.command, icon: null, pick: { kind: "action", target: "downloads" } });
    result.push({ label: LABELS.zen, tag: LABELS.command, icon: null, pick: { kind: "action", target: "zen" } });
    result.push({ label: LABELS.zoomReset, tag: LABELS.command, icon: null, pick: { kind: "action", target: "zoom_reset" } });
    result.push({ label: LABELS.clear, tag: LABELS.command, icon: null, pick: { kind: "action", target: "clear" } });
    result.push({ label: LABELS.newTab, tag: LABELS.command, icon: null, pick: { kind: "new_tab", target: "" } });
    return result;
}

function render() {
    const q = query.value.trim().toLowerCase();
    const pool = baseItems();
    let filtered = q
        ? pool.filter(function(it) { return it.label.toLowerCase().indexOf(q) !== -1 || (it.pick.target || "").toLowerCase().indexOf(q) !== -1; })
        : pool;
    filtered = filtered.slice(0, 9);
    if (q) {
        filtered.unshift({ label: query.value.trim(), tag: LABELS.web, icon: null, pick: { kind: "url", target: query.value.trim() } });
    }
    items = filtered;
    if (cursor >= items.length) cursor = 0;
    list.innerHTML = "";
    if (!items.length) {
        const e = document.createElement("div");
        e.className = "empty";
        e.textContent = EMPTY_TEXT;
        list.appendChild(e);
        return;
    }
    items.forEach(function(it, idx) {
        const row = document.createElement("div");
        row.className = "row" + (idx === cursor ? " active" : "");
        row.innerHTML = '<div class="left">' + (it.icon || '<svg viewBox="0 0 24 24"><circle cx="11" cy="11" r="7"/><path d="M20 20l-4-4"/></svg>') + '<span class="text"></span></div><span class="tag"></span>';
        row.querySelector(".text").textContent = it.label;
        row.querySelector(".tag").textContent = it.tag;
        row.addEventListener("mouseenter", function() { cursor = idx; highlight(); });
        row.addEventListener("mousedown", function(e) {
            e.preventDefault();
            commit(it);
        });
        list.appendChild(row);
    });
}

function highlight() {
    document.querySelectorAll(".row").forEach(function(el, idx) {
        el.classList.toggle("active", idx === cursor);
    });
}

function commit(it) {
    if (!it) return;
    const pick = it.pick;
    if (pick.kind === "action") {
        if (pick.target === "downloads") post({ cmd: "open_downloads" });
        else if (pick.target === "zen") post({ cmd: "hotkey", action: "toggle_zen" });
        else if (pick.target === "zoom_reset") post({ cmd: "hotkey", action: "zoom_reset" });
        else if (pick.target === "clear") post({ cmd: "clear_browsing_data" });
        post({ cmd: "spotlight_close" });
        return;
    }
    post({ cmd: "spotlight_pick", kind: pick.kind, target: pick.target || "", tab_id: pick.tab_id || 0 });
}

query.addEventListener("input", function() { cursor = 0; render(); });
query.addEventListener("keydown", function(e) {
    if (e.key === "Escape") {
        e.preventDefault();
        post({ cmd: "spotlight_close" });
    } else if (e.key === "ArrowDown") {
        e.preventDefault();
        cursor = Math.min(cursor + 1, Math.max(items.length - 1, 0));
        highlight();
    } else if (e.key === "ArrowUp") {
        e.preventDefault();
        cursor = Math.max(cursor - 1, 0);
        highlight();
    } else if (e.key === "Enter") {
        e.preventDefault();
        commit(items[cursor]);
    }
});

document.body.addEventListener("mousedown", function(e) {
    if (!e.target.closest("#card")) {
        post({ cmd: "spotlight_close" });
    }
});

render();
query.focus();
</script>
</body>
</html>"####;

    html.replace("__PLACEHOLDER__", placeholder)
        .replace("__LABELS__", &labels.to_string())
        .replace("__STATE__", state_json)
        .replace("__EMPTY__", &serde_json::to_string(empty).unwrap_or_else(|_| "\"\"".to_string()))
}

pub fn build_split_handle_html() -> String {
    r####"<!DOCTYPE html>
<html><head><meta charset="UTF-8"><style>
* { margin: 0; padding: 0; box-sizing: border-box; }
html, body { width: 100%; height: 100%; background: transparent; cursor: col-resize; overflow: hidden; }
#bar { position: absolute; left: 2px; top: 0; bottom: 0; width: 2px; background: rgba(255, 255, 255, 0.10); transition: background 0.2s ease; }
body:hover #bar { background: rgba(255, 255, 255, 0.28); }
</style></head><body><div id="bar"></div><script>
let dragging = false;
function post(payload) {
    try { if (window.ipc && window.ipc.postMessage) window.ipc.postMessage(JSON.stringify(payload)); } catch (_) {}
}
document.body.addEventListener("mousedown", function(e) {
    if (e.button !== 0) return;
    dragging = true;
    e.preventDefault();
});
window.addEventListener("mousemove", function(e) {
    if (!dragging) return;
    post({ cmd: "split_ratio", scroll_y: e.screenX });
});
window.addEventListener("mouseup", function() { dragging = false; });
</script></body></html>"####.to_string()
}

pub fn build_peek_bar_html(url: &str, language: &str) -> String {
    let en = language == "en";
    let labels = serde_json::json!({
        "open": if en { "Open as tab" } else { "Открыть вкладкой" },
        "copy": if en { "Copy link" } else { "Скопировать ссылку" },
        "close": if en { "Close" } else { "Закрыть" }
    });
    let html = r####"<!DOCTYPE html>
<html lang="ru"><head><meta charset="UTF-8"><style>
* { margin: 0; padding: 0; box-sizing: border-box; user-select: none; font-family: -apple-system, BlinkMacSystemFont, "SF Pro Text", "Inter", "Segoe UI", sans-serif; }
html, body { width: 100%; height: 100%; background: transparent; overflow: hidden; }
#bar {
    position: absolute; inset: 0;
    background: linear-gradient(135deg, rgba(255,255,255,0.10), rgba(255,255,255,0.03)), rgba(24, 24, 28, 0.97);
    border: 1px solid rgba(255, 255, 255, 0.14);
    border-bottom: none;
    border-radius: 16px 16px 0 0;
    box-shadow: inset 0 1px 0.5px rgba(255,255,255,0.3), 0 -12px 30px -12px rgba(0,0,0,0.9);
    display: flex; align-items: center; gap: 10px; padding: 0 14px;
}
#host { flex: 1; color: #86868B; font-size: 12px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.btn {
    width: 30px; height: 30px; border-radius: 9px;
    border: 1px solid rgba(255,255,255,0.12);
    background: rgba(255,255,255,0.05);
    color: #F5F5F7; display: flex; align-items: center; justify-content: center;
    cursor: pointer; transition: background 0.2s cubic-bezier(0.22,1,0.36,1);
}
.btn:hover { background: rgba(255,255,255,0.13); }
.btn svg { width: 14px; height: 14px; stroke: currentColor; fill: none; stroke-width: 1.5; }
</style></head><body>
<div id="bar">
    <span id="host"></span>
    <button class="btn" id="open" title="__OPEN__"><svg viewBox="0 0 24 24"><path d="M14 3h7v7"/><path d="M21 3l-9 9"/><path d="M19 14v5a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2h5"/></svg></button>
    <button class="btn" id="copy" title="__COPY__"><svg viewBox="0 0 24 24"><rect x="9" y="9" width="12" height="12" rx="2"/><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"/></svg></button>
    <button class="btn" id="close" title="__CLOSE__"><svg viewBox="0 0 24 24"><path d="M18 6L6 18M6 6l12 12"/></svg></button>
</div>
<script>
const LABELS = __LABELS__;
const URL_VALUE = __URL__;
function post(payload) {
    try { if (window.ipc && window.ipc.postMessage) window.ipc.postMessage(JSON.stringify(payload)); } catch (_) {}
}
document.getElementById("host").textContent = URL_VALUE.replace(/^https?:\/\//, "");
document.title = LABELS.open;
document.getElementById("open").addEventListener("click", function() { post({ cmd: "peek_expand" }); });
document.getElementById("copy").addEventListener("click", function() { post({ cmd: "peek_copy" }); });
document.getElementById("close").addEventListener("click", function() { post({ cmd: "peek_close" }); });
document.addEventListener("keydown", function(e) {
    if (e.key === "Escape") post({ cmd: "peek_close" });
});
</script></body></html>"####;
    html.replace("__LABELS__", &labels.to_string())
        .replace("__URL__", &serde_json::to_string(url).unwrap_or_else(|_| "\"\"".to_string()))
        .replace("__OPEN__", if en { "Open as tab" } else { "Открыть вкладкой" })
        .replace("__COPY__", if en { "Copy link" } else { "Скопировать ссылку" })
        .replace("__CLOSE__", if en { "Close" } else { "Закрыть" })
}

pub fn build_peek_backdrop_html() -> String {
    r####"<!DOCTYPE html>
<html><head><meta charset="UTF-8"><style>
* { margin: 0; padding: 0; box-sizing: border-box; }
html, body { width: 100%; height: 100%; background: rgba(0, 0, 0, 0.52); overflow: hidden; cursor: default; }
</style></head><body><script>
document.body.addEventListener("mousedown", function() {
    try { if (window.ipc && window.ipc.postMessage) window.ipc.postMessage(JSON.stringify({ cmd: "peek_close" })); } catch (_) {}
});
</script></body></html>"####.to_string()
}
pub fn build_intro_html() -> String {
    r####"<!DOCTYPE html>
<html lang="ru">
<head>
<meta charset="UTF-8">
<title>Onyx</title>
<style>
* { margin: 0; padding: 0; box-sizing: border-box; user-select: none; }
html, body {
    width: 100%;
    height: 100%;
    background: #000000;
    overflow: hidden;
    font-family: -apple-system, BlinkMacSystemFont, "SF Pro Text", "Inter", "Segoe UI", sans-serif;
}
#stage {
    position: absolute;
    inset: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    background: radial-gradient(circle at 50% 45%, rgba(255, 255, 255, 0.035), transparent 62%), #000000;
    animation: stageIn 0.5s cubic-bezier(0.22, 1, 0.36, 1);
}
#stage.out { animation: stageOut 0.45s cubic-bezier(0.22, 1, 0.36, 1) forwards; }
@keyframes stageIn { from { opacity: 0; } to { opacity: 1; } }
@keyframes stageOut { from { opacity: 1; } to { opacity: 0; } }
#word {
    color: #F5F5F7;
    font-size: 96px;
    line-height: 1;
    letter-spacing: -0.02em;
    transition: opacity 0.22s ease;
}
#word.fade { opacity: 0; }
.f1 { font-family: -apple-system, BlinkMacSystemFont, "SF Pro Display", "Inter", sans-serif; font-weight: 700; letter-spacing: -0.03em; }
.f2 { font-family: Georgia, "Times New Roman", serif; font-weight: 400; font-style: italic; letter-spacing: 0.01em; }
.f3 { font-family: "SF Mono", "Cascadia Mono", "Consolas", monospace; font-weight: 500; letter-spacing: 0.12em; font-size: 72px; }
.f4 { font-family: "Arial Black", "Segoe UI", sans-serif; font-weight: 900; letter-spacing: -0.04em; }
.f5 { font-family: -apple-system, BlinkMacSystemFont, "SF Pro Display", sans-serif; font-weight: 200; letter-spacing: 0.28em; font-size: 74px; }
#caption {
    position: absolute;
    bottom: 54px;
    left: 0;
    right: 0;
    text-align: center;
    color: #3D3D42;
    font-size: 12px;
    letter-spacing: 0.34em;
    text-transform: uppercase;
    opacity: 0;
    animation: capIn 0.6s ease 0.5s forwards;
}
@keyframes capIn { to { opacity: 1; } }
#skip {
    position: absolute;
    inset: 0;
    cursor: pointer;
}
</style>
</head>
<body>
<div id="stage">
    <div id="word" class="f1">HELLO</div>
    <div id="caption">Onyx</div>
    <div id="skip"></div>
</div>
<script>
function post(payload) {
    try { if (window.ipc && window.ipc.postMessage) window.ipc.postMessage(JSON.stringify(payload)); } catch (_) {}
}
const word = document.getElementById("word");
const stage = document.getElementById("stage");
const classes = ["f1", "f2", "f3", "f4", "f5"];
let step = 0;
let finished = false;

const timer = setInterval(function() {
    word.classList.add("fade");
    setTimeout(function() {
        step += 1;
        if (step >= classes.length) {
            finish();
            return;
        }
        word.className = classes[step];
        word.classList.remove("fade");
    }, 220);
}, 520);

function finish() {
    if (finished) return;
    finished = true;
    clearInterval(timer);
    stage.classList.add("out");
    setTimeout(function() {
        post({ cmd: "intro_done" });
    }, 460);
}

document.getElementById("skip").addEventListener("mousedown", finish);
document.addEventListener("keydown", function(e) {
    if (e.key === "Escape" || e.key === "Enter" || e.key === " ") finish();
});
setTimeout(finish, 4200);
</script>
</body>
</html>"####.to_string()
}
