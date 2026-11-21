# Spotify-AdBlock

Десктопное приложение **Spotify Web Player** на Rust + Tauri 2 (WebView2) со встроенным
блокировщиком рекламы **uBlock Origin Lite** `2026.1116.1650` (Manifest V3).

Открывает `https://open.spotify.com/` в отдельном окне; расширение загружается в
WebView2 через `CoreWebView2Profile.AddBrowserExtension`, поэтому работают
декларативные правила `declarativeNetRequest` (DNR).

## Версии (обновлены 2026-11-21)

| Компонент | Было | Стало |
|---|---|---|
| Rust | 1.96.0 | **1.100.0** |
| rustup | 1.29.0 | **1.29.3** |
| pake-cli (глобально) | 3.19.0 | **3.20.0** |
| Tauri CLI (локально в проекте) | 2.12.4 | **2.12.6** |
| `tauri` | 2.10.2 | **2.12.7** |
| `tauri-build` | 2.5.5 | **2.7.6** |
| `tauri-plugin-single-instance` | 2.4.0 | **2.5.5** |
| Node.js | 24.18.0 | 24.18.0 (LTS, актуальна) |
| WebView2 Runtime | 157.0.4341.60 | 157.0.4341.60 (актуален) |

`Cargo.lock` фиксирует согласованный набор Tauri. `tauri 2.12.7` совместим с
`tauri-build 2.7.6` и `tauri-plugin-single-instance 2.5.5`, поэтому дополнительных
пинов, как в `youtube-app`, здесь не требуется.

## Требования

- Windows 10/11, WebView2 Runtime **1.0.2210+** (проверено на `157.0.4341.60`).
- Rust 1.77.2+ (сборка проверена на 1.100.0).
- Node.js 20+ (проверено на 24.18.0) и локальный `@tauri-apps/cli 2.12.6`.

## Сборка

```powershell
cd C:\Users\oleg\Desktop\~AI~\spotify-app
.\build.ps1
```

Или вручную:

```powershell
npm install
npm run build
```

Готовый установщик:

```text
src-tauri\target\release\bundle\msi\Spotify-AdBlock_1.0.0_x64_en-US.msi
```

`build.ps1` копирует его в корень проекта как `Spotify-AdBlock.msi`.

Установка — обычный MSI (per-machine, нужен UAC). После установки приложение
появляется в меню «Пуск»: **Spotify-AdBlock**.

## Как подключается блокировщик

1. `src-tauri/extensions/ubol/` — распакованное расширение uBO Lite.
2. При сборке Tauri копирует `src-tauri/extensions/**` в ресурсы установщика.
3. В `src-tauri/src/main.rs` окно создаётся с:

   ```rust
   .browser_extensions_enabled(true)
   .extensions_path(resource_dir.join("extensions"))
   ```

   Wry перебирает **подпапки** каталога и для каждой вызывает
   `CoreWebView2Profile.AddBrowserExtension`. В `extensions/` должна лежать ровно одна
   папка расширения (`ubol`), а не файлы.
4. `AddBrowserExtension` асинхронный. Приложение показывает локальный экран загрузки и
   через 1.5 с переходит на Spotify — к этому моменту правила уже активны.

## Вход в Spotify

- Поддерживается обычный вход по email/паролю.
- OAuth-вход через Google/Facebook/Apple открывается в отдельном окне WebView2:
  `on_new_window(...) → NewWindowResponse::Allow`. Окно использует тот же профиль,
  поэтому сессия попадает в приложение.
- Сессия хранится в `%LOCALAPPDATA%\com.shtakan.spotifyadblock` и переживает перезапуск.

## Ограничения

- В WebView2 нет панели расширений и попапа uBO Lite: блокировщик работает «молча».
- uBOL блокирует рекламные и трекинговые запросы (DNR). Встроенные аудио-вставки Spotify
  приходят с собственного CDN внутри DRM-потока и могут не блокироваться полностью —
  это ограничение DNR-блокировщика, а не приложения.
- Для воспроизведения нужен DRM (Widevine/PlayReady). WebView2 на Windows поддерживает
  защищённые медиа; при первом запуске может потребоваться загрузка компонента DRM.
- Расширение не подписано и не публикуется в Web Store — загружается как распакованное
  из папки установки.

## Файлы

- `src-tauri/src/main.rs` — окно, single-instance, путь к расширениям, задержка навигации,
  обработка OAuth-попапов.
- `src-tauri/tauri.conf.json` — продукт, MSI, ресурсы, иконки.
- `src-tauri/Cargo.lock` — зафиксированные версии Tauri.
- `src-tauri/extensions/ubol/` — uBlock Origin Lite.
- `src-tauri/icons/` — иконки (`source.png` — исходник 1024×1024).
- `ui/index.html` — экран загрузки.
- `make-icon.ps1` — генерация `src-tauri/icons/source.png`.
- `build.ps1` — сборка MSI и копирование в корень.
- `package.json` — локальный Tauri CLI 2.12.6.

## Проверено

Сборка и установка на Windows 11, WebView2 Runtime `157.0.4341.60`:

- MSI установлен в `C:\Program Files\Spotify-AdBlock` (exe + 988 файлов расширения),
  ярлык — в меню «Пуск».
- `https://open.spotify.com/` загружается: заголовок
  «Spotify - Web Player: Listen to Music, Podcasts, and Audiobooks Online», русский
  интерфейс с кнопками «Войти» / «Зарегистрироваться».
- Service worker расширения запущен:
  `chrome-extension://<id>/js/background.js`, версия `2026.1116.1650`.
- DNR-правила активны: `ublock-filters`, `easylist`, `easyprivacy`, `pgl`,
  `ublock-badware`, `urlhaus-full`, `rus-0`.
- Проверка блокировки: `https://static.doubleclick.net/instream/ad_status.js`
  перенаправляется на
  `chrome-extension://<id>/web_accessible_resources/doubleclick_instream_ad_status.js`
  (`redirected: true`).
- OAuth-попап: `window.open(...)` создаёт отдельное окно WebView2 с тем же профилем;
  переход Spotify → `accounts.google.com` работает.
- Вход через Google выполнен прямо в приложении: после возврата на
  `open.spotify.com` видны кнопка профиля, поиск и медиатека (плейлисты, «Любимые
  треки»), кнопок «Войти»/«Зарегистрироваться» нет. Сессия сохраняется в
  `%LOCALAPPDATA%\com.shtakan.spotifyadblock`.
- DRM доступен: `navigator.requestMediaKeySystemAccess` подтверждает **Widevine**
  (`com.widevine.alpha`) и **PlayReady** (`com.microsoft.playready`), поэтому
  воспроизведение защищённого контента Spotify поддерживается.
- Повторный запуск не создаёт второй процесс (single-instance).
