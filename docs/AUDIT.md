# AUDIT E0 — фактическая карта проекта

Дата: 2026-11-21. Режим: READ-ONLY (созданы только этот файл и `docs/PLAN.md`).
Корень проекта: `C:\Users\oleg\Desktop\~AI~\spotify-app`.
Все пути ниже — относительно корня. Каждый факт имеет источник: `файл:строка` или `команда → результат`.

## A. Стек и версии

| # | Факт | Значение | Источник |
|---|---|---|---|
| A1 | Мажорная версия Tauri | 2 | `src-tauri/Cargo.toml:13` — `tauri = { version = "=2.12.7", features = [] }` |
| A1 | Точная версия tauri | 2.12.7 | `src-tauri/Cargo.lock:3587-3588` — `name = "tauri"`, `version = "2.12.7"` |
| A1 | tauri-build | 2.7.6 | `src-tauri/Cargo.toml:10`; `src-tauri/Cargo.lock:3639` |
| A2 | Плагины tauri | только `tauri-plugin-single-instance` 2.5.5 | `src-tauri/Cargo.toml:14`; `src-tauri/Cargo.lock:3702-3703` |
| A2 | Других плагинов нет | global-shortcut, window-state, tray, positioner — отсутствуют | grep `name = "tauri-plugin-..."` по `src-tauri/Cargo.lock` → единственное совпадение `tauri-plugin-single-instance` (стр. 3702) |
| A2 | Features крейта tauri | `features = []` → только default-набор | `src-tauri/Cargo.toml:13` |
| A2 | Default-набор tauri 2.12.7 | `wry, compression, common-controls-v6, dynamic-acl, x11, dbus` | реестр cargo: `tauri-2.12.7/Cargo.toml:79-86` |
| A2 | `tray-icon` НЕ включён | фича существует, но не активирована | `tauri-2.12.7/Cargo.toml:124` (`tray-icon = ["dep:tray-icon"]`) + `src-tauri/Cargo.toml:13` (`features = []`) |
| A2 | `devtools` НЕ включён | фича есть, не активирована | `tauri-2.12.7/Cargo.toml:87` |
| A2 | `image-png`/`image-ico` НЕ включены | фичи есть, не активированы | `tauri-2.12.7/Cargo.toml:92-93` |
| A2 | Пакеты muda / tray-icon / window-vibrancy в Cargo.lock | есть, но это НЕ доказательство включения | `src-tauri/Cargo.lock:2167` (muda), `:4124` (tray-icon), `:4526` (window-vibrancy). Lock-файл feature-агностичен |
| A2 | souvlaki / global-hotkey / window-state | в lock отсутствуют | grep по `src-tauri/Cargo.lock` → 0 совпадений |
| A3 | Node / npm | 24.18.0 / 12.2.0 | `node -v; npm -v` → `v24.18.0`, `12.2.0` |
| A3 | npm-скрипты | `tauri` = `tauri`; `build` = `tauri build --bundles msi` | `package.json:6-9` |
| A3 | Единственная dev-зависимость | `@tauri-apps/cli` 2.12.6 | `package.json:10-12`; `package-lock.json:15` — `"version": "2.12.6"` |
| A3 | Фронтенд-сборщик | отсутствует (нет vite/webpack/tsc) | `package.json:6-12` — только два скрипта и один devDependency |
| A3 | Что грузится в окно | сначала локальный `ui/index.html`, затем `https://open.spotify.com/` | `src-tauri/src/main.rs:45` (`WebviewUrl::App("index.html")`), `main.rs:59-62` (sleep 1500 мс → `navigate(SPOTIFY_URL)`), `main.rs:7` |

## B. Окно и загрузка

### B4. Где создаётся окно

Окно создаётся в Rust, не в конфиге: `src-tauri/tauri.conf.json:10` — `"windows": []` (пустой массив).

| Поле | Фактическое значение | Источник |
|---|---|---|
| url | `WebviewUrl::App("index.html")` | `src-tauri/src/main.rs:45` |
| title | `"Spotify"` | `main.rs:47` |
| inner_size | 1280.0 × 800.0 | `main.rs:48` |
| min_inner_size | 720.0 × 520.0 | `main.rs:49` |
| browser_extensions_enabled | `true` | `main.rs:50` |
| extensions_path | `extensions_dir(app.handle())` | `main.rs:51` |
| on_new_window | `NewWindowResponse::Allow` | `main.rs:54` |
| decorations | не задано | цепочка builder: `main.rs:42-55` — вызовов `decorations`/`transparent`/`visible`/`theme`/`shadow` нет |
| transparent | не задано | то же |
| visible | не задано | то же |
| theme | не задано | то же |
| shadow | не задано | то же |
| userAgent | не задано | то же |
| additionalBrowserArgs | не задано | то же |

Значение по умолчанию для `decorations` из док-строки исходников не вычитано (см. «НЕИЗВЕСТНО»); в коде проекта поле не задаётся — это факт.

### B5. Remote URL и IPC

| Факт | Значение | Источник |
|---|---|---|
| Каталог capabilities | отсутствует | glob `src-tauri/capabilities/**/*` и `src-tauri/*.json` → найден только `src-tauri/tauri.conf.json` |
| `gen/schemas/capabilities.json` | `{}` | чтение файла: строка 1 — `{}` |
| `remote.urls` | не объявлен | capabilities-каталога нет; `capabilities.json` пуст |
| CSP | `null` | `src-tauri/tauri.conf.json:12` |
| Разрешение IPC для open.spotify.com | отсутствует | следствие двух строк выше |

Вывод по фактам: удалённая страница Spotify не получает прав Tauri IPC; окно создаётся в Rust, JS-мост со стороны проекта не используется.

### B6. Все точки инжекции скриптов

| Точка | Наличие | Источник |
|---|---|---|
| `initialization_script` | нет | grep по `src-tauri/src/main.rs` → 0 совпадений; весь builder — `main.rs:42-55` |
| `initialization_script_for_all_frames` | нет | то же |
| `include_str!` | нет | то же |
| `evaluate_js` / `eval` | нет | то же |
| Инжекция на события | нет | в файле только `setup`, `plugin`, `build`, `run` (`main.rs:29-73`) |
| Единственный механизм внедрения кода | загрузка браузерного расширения WebView2: `browser_extensions_enabled(true)` + `extensions_path(...)` | `main.rs:50-51`; `CHANGELOG.md:15-16` (соответствие `CoreWebView2Profile.AddBrowserExtension`) |

## C. Блокировщик (без вскрытия логики)

| Вопрос | Ответ | Источник |
|---|---|---|
| Имя модуля | `src-tauri/extensions/ubol` (uBO Lite 2026.1116.1650, MV3) | `CHANGELOG.md:13`; `src-tauri/extensions/ubol/manifest.json:11-14` (service worker), `:23-43` (DNR rulesets) |
| Чем подключён | ресурс пакета + загрузка расширения WebView2 | `src-tauri/tauri.conf.json:26` — `"resources": ["extensions/**/*"]`; `main.rs:50-51` |
| Как выбирается путь | `resource_dir()/extensions`, если там есть `ubol/manifest.json`, иначе `CARGO_MANIFEST_DIR/extensions` | `main.rs:14-27` |
| Маркер загрузки в DOM/window/localStorage | НЕТ | в проекте нет ни одного внедряемого скрипта (B6) |
| Наблюдаемый побочный артефакт | каталог `%LOCALAPPDATA%\com.shtakan.spotifyadblock\EBWebView` существует | glob по `%LOCALAPPDATA%\com.shtakan.spotifyadblock` |
| Пригоден ли артефакт как маркер | нет: видны только `BrowserMetrics-spare.pma`, `Last Version`, `Local State`, `Variations*`; каталога `Default` не наблюдалось | glob `EBWebView/*` |

Итог по C7: проверяемого «маркера загрузки» в коде нет. Проверка факта загрузки требует рантайм-наблюдения (WebView2/DevTools или сетевой тест на редирект `ad_status.js`) — это работа E1, не E0.

## D. Что уже есть из «нативности»

| Ключевое слово | Найдено | Источник |
|---|---|---|
| titlebar / decorations / drag-region | нет | grep по `src-tauri/src/main.rs`, `tauri.conf.json`, `Cargo.toml`, `ui/index.html` → 0 совпадений |
| start_dragging | нет | то же |
| minimize / maximize / toggle_maximize | только `window.unminimize()` при повторном запуске | `main.rs:33` |
| tray | нет | `Cargo.toml:13` (`features = []`); пакет в lock есть, фича не включена (A2) |
| single_instance | да | `main.rs:31`; `Cargo.toml:14` |
| window_state (сохранение геометрии) | нет | grep `Cargo.lock` → 0; `Cargo.toml` → 0 |
| global_shortcut | нет | `Cargo.toml` → 0; `Cargo.lock` → 0 |
| media / souvlaki / hotkey | нет | `Cargo.lock` → 0 совпадений по `souvlaki|global-hotkey` |
| zoom | нет | grep по `main.rs`, `ui/index.html` → 0 |
| contextmenu | нет | `ui/index.html` → 0 |
| scrollbar | нет | `ui/index.html` → 0 |

### D9. Иконки

Реально лежат в `src-tauri/icons` (18 файлов): `128x128.png` 9675 Б, `128x128@2x.png` 19525 Б, `32x32.png` 2034 Б, `64x64.png` 4634 Б, `Square107x107Logo.png` 7937 Б, `Square142x142Logo.png` 10874 Б, `Square150x150Logo.png` 11340 Б, `Square284x284Logo.png` 21902 Б, `Square30x30Logo.png` 1815 Б, `Square310x310Logo.png` 23971 Б, `Square44x44Logo.png` 2855 Б, `Square71x71Logo.png` 5159 Б, `Square89x89Logo.png` 6649 Б, `StoreLogo.png` 3467 Б, `icon.icns` 182129 Б, `icon.ico` 33000 Б, `icon.png` 41223 Б, `source.png` 30553 Б (glob `src-tauri/icons/*`).

В конфиге перечислены 4: `icons/32x32.png`, `icons/128x128.png`, `icons/128x128@2x.png`, `icons/icon.ico` (`tauri.conf.json:20-25`).

Не используется 14 файлов (`64x64.png`, `icon.png`, `icon.icns`, `StoreLogo.png`, `Square*.png`, `source.png`) — для MSI это не ошибка, но и не задействовано.

### D10. Последний артефакт сборки

| Артефакт | Размер | Источник |
|---|---|---|
| `src-tauri/target/release/bundle/msi/Spotify-AdBlock_1.0.0_x64_en-US.msi` | 16 411 519 Б | glob `src-tauri/target/release/bundle/**/*.msi` |
| `Spotify-AdBlock.msi` (копия в корне) | 16 411 519 Б | glob корня |
| `src-tauri/target/release/spotify-adblock.exe` | 7 244 288 Б | glob `src-tauri/target/release/*` |

Дата MSI: mtime 2026-11-21 (epoch 1795247071628 из glob details по `target/release`).

## E. Риски при `decorations:false` и верхнем отступе (только наш код)

| Риск | Факт | Источник |
|---|---|---|
| Кастомный заголовок отсутствует | ни одной кнопки/разметки заголовка нет; всё придётся добавлять | grep D8 → 0 совпадений |
| Стартовый экран завязан на `height:100%` | `html, body { height: 100% }`, body — flex-колонка по центру | `ui/index.html:12-25` |
| `100vh` / fixed / sticky в нашем коде | нет | grep `100vh|position: fixed|position: sticky` по `ui/index.html` → 0 совпадений |
| Свои скролл-контейнеры | нет (страница — один статичный экран) | `ui/index.html:86-90` |
| IPC для кнопок заголовка | прав нет (B5); вызовы `window.*` из UI потребуют capabilities и разрешения для remote-origin | `tauri.conf.json:10-13`; `gen/schemas/capabilities.json` = `{}` |
| Жёсткая задержка 1500 мс | первый переход на Spotify всегда через фиксированную паузу, без обратной связи о готовности расширения | `main.rs:12`, `main.rs:59` |
| Попапы OAuth | все новые окна разрешены без фильтрации | `main.rs:54` |
| Закрытие окна | трея нет → закрытие окна завершает процесс (обработчика нет) | D8: tray/close-обработчиков 0 |

## НЕИЗВЕСТНО

1. Точные значения по умолчанию для `decorations`, `transparent`, `shadow` в tauri 2.12.7 — док-строки не вычитаны; в нашем коде поля не заданы. Проверять в E1.
2. Загружается ли uBOL в рантайме на этой машине: маркера нет (C7), запуск приложения в E0 запрещён.
3. Установлен ли сейчас MSI в `C:\Program Files\Spotify-AdBlock` — не проверялось.
4. Что рендерит Spotify внутри WebView2 (fixed-хедеры, скролл-контейнеры) — по заданию не догадываемся; это чужой DOM.
5. Включён ли `tray-icon` в собранном exe косвенно — фича не включена в манифесте (A2), бинарную проверку не делали.
6. Причина отсутствия каталога `Default` в профиле WebView2 — не исследовано.

## Ограничения аудита

- Сборка не запускалась, приложение не запускалось (режим E0).
- `CHANGELOG.md` и `README.ru.md` содержат авторские утверждения о проверках; здесь они помечены как авторские, а не как мои измерения.
