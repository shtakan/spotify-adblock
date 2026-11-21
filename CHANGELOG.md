# Changelog

Все заметные изменения проекта. Формат — [Keep a Changelog](https://keepachangelog.com/ru/1.1.0/).

## [1.0.0] - 2026-11-21

Первая сборка Spotify-приложения с блокировщиком рекламы.

### Добавлено

- Приложение **Spotify-AdBlock** на Rust + Tauri 2 (WebView2) для
  `https://open.spotify.com/`.
- Встроенный **uBlock Origin Lite 2026.1116.1650** (Manifest V3) в
  `src-tauri/extensions/ubol`.
- Загрузка расширения через `browser_extensions_enabled(true)` +
  `extensions_path(...)` → `CoreWebView2Profile.AddBrowserExtension`.
- Экран загрузки и отложенная навигация на 1.5 с (расширение ставится асинхронно).
- Вход через OAuth-попапы: `on_new_window(...) → NewWindowResponse::Allow`.
- Single-instance, MSI-установщик, иконка Spotify-стиля, ярлык в меню «Пуск».

### Обновлено

- Rust 1.96.0 → 1.100.0, rustup 1.29.0 → 1.29.3.
- pake-cli 3.19.0 → 3.20.0.
- Tauri CLI 2.12.4 → 2.12.6, `tauri` 2.10.2 → 2.12.7,
  `tauri-build` 2.5.5 → 2.7.6, `tauri-plugin-single-instance` 2.4.0 → 2.5.5.

### Проверено

- MSI установлен в `C:\Program Files\Spotify-AdBlock` (988 файлов расширения).
- `https://open.spotify.com/` загружается, service worker uBO Lite `2026.1116.1650`
  запущен; DNR-списки включены.
- `https://static.doubleclick.net/instream/ad_status.js` перенаправляется на
  noop-заглушку расширения.
- OAuth-попап открывается в отдельном окне WebView2 с общим профилем.
- Вход через Google выполнен в приложении: доступны профиль, поиск и медиатека;
  сессия сохраняется.
- Widevine и PlayReady доступны через EME — DRM-воспроизведение поддерживается.
- Повторный запуск не создаёт второй процесс.
