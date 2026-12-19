# grapeGram

[![Build](https://github.com/kesakuuta/grapeGram/actions/workflows/build.yml/badge.svg?branch=main)](https://github.com/kesakuuta/grapeGram/actions/workflows/build.yml)
[![Badge data](https://github.com/kesakuuta/grapeGram/actions/workflows/badge-data.yml/badge.svg?branch=main)](https://github.com/kesakuuta/grapeGram/actions/workflows/badge-data.yml)
[![License: GPL-3.0](https://img.shields.io/badge/license-GPL--3.0-blue.svg)](LICENSE)

**grapeGram** — модифицированный Telegram-клиент для Android на базе
[exteraless](https://github.com/exteraless/exteraless), с собственным
оверлеем, Rust-инструментами и инфраструктурой бейджей.

Репозиторий содержит исходный код оверлея и materializer, конфигурацию
зафиксированной upstream-базы, серверную часть бейджей, данные и подписи,
документацию и GitHub Actions для проверок и сборки APK.

> grapeGram — независимый проект. Авторы Telegram, Cherrygram, exteraGram
> и exteraless не связаны с ним и не несут ответственности за его поддержку.

## Содержание

- [Возможности и состав](#возможности-и-состав)
- [Структура репозитория](#структура-репозитория)
- [Сборка и CI](#сборка-и-ci)
- [Бейджи и безопасность](#бейджи-и-безопасность)
- [Разработка](#разработка)
- [Документация и авторство](#документация-и-авторство)
- [Лицензия](#лицензия)

## Возможности и состав

- **Android-клиент.** Исходная база загружается по зафиксированному commit,
  после чего к ней применяется grapeGram overlay.
- **Rust.** Отдельные crates для materializer, инструментов и сервисной
  логики бейджей. Android UI и интеграция с Android API остаются на стороне
  клиентского проекта.
- **Бейджи.** Публичные JSON-данные, JSON Schema и подписи Ed25519.
  Клиент может проверить подлинность опубликованных данных по встроенному
  публичному ключу.
- **Backend.** API выдачи бейджей, Telegram long polling bot и CLI для
  администрирования. Android-панель управления выдачей пока не подключена.
- **Иконки.** Набор из девяти вариантов и машиночитаемый каталог.
- **CI.** Отдельные проверки Python/данных, Rust-тесты и Android APK build.

Состав upstream-базы задаётся в `client/config.json`. Сейчас там закреплён
`exteraless/exteraless` на commit
`0a2820e71d0b59993eac9d018912518b751636f1` (branch `main`, checked 2026-12-19). Ревизии Cherrygram и exteraGram и статус переноса модулей — в `client/upstreams.json`.
Не обновляйте этот pin автоматически: сначала проверьте совместимость
оверлея и успешность сборки.

## Структура репозитория

| Путь | Назначение |
|---|---|
| `.github/workflows/` | GitHub Actions: Android build и проверки данных |
| `client/config.json` | commit pin основной upstream-базы и настройки materializer |
| `client/upstreams.json` | зафиксированные ревизии всех трёх upstream-проектов и статус интеграции |
| `client/overlay/` | патчи и файлы grapeGram, накладываемые на upstream |
| `rust/materializer/` | Rust materializer клиентского исходного дерева |
| `rust/badge-tools/` | Rust-инструменты для данных бейджей |
| `rust/badge-service/` | Rust-компонент сервисной логики бейджей |
| `rust/badge-jni/` | JNI-интеграция |
| `backend/` | API, Telegram bot, admin CLI и systemd units |
| `data/` | публичные данные, схемы, публичные ключи и подписи |
| `scripts/` | генерация ключей, канонизация и проверка подписей |
| `tests/` | Python-тесты |
| `assets/icons/` | исходные иконки и их каталог |
| `docs/` | архитектура, сборка, Rust, бейджи и иконки |
| `CREDITS.md` | авторство и upstream-компоненты |

## Сборка и CI

Сборка Android-клиента выполняется в GitHub Actions — workflow
[`build.yml`](.github/workflows/build.yml).

Workflow состоит из трёх jobs:

1. **data** — Python unit-тесты и проверка Ed25519-подписей опубликованных
   файлов бейджей и владельцев.
2. **rust** — тесты crates materializer, badge-tools и badge-service,
   а также проверка сборки badge-jni.
3. **apk** — загрузка закреплённой upstream-базы с submodules, применение
   Rust materializer, проверка идентификаторов grapeGram, сборка release APK,
   проверка подписи APK и публикация артефакта.

После успешного выполнения APK находится в артефактах workflow
под именем **`grapeGram-signed`**. Это артефакт сборки, а не GitHub Release.

Отдельный workflow
[`badge-data.yml`](.github/workflows/badge-data.yml) запускает проверки
при изменениях в `data/`, `backend/`, `scripts/` и `tests/`.

### Что нужно для локальной разработки

- Git и Python 3.11;
- Rust stable и Cargo для Rust crates;
- для полной Android-сборки — JDK 21, Android SDK/NDK и CMake версий,
  указанных в workflow, а также достаточно места для upstream-исходников
  и Android build cache.

Полная сборка Telegram-клиента ресурсоёмкая. CI — основной воспроизводимый
путь сборки; не считайте успешные unit-тесты Rust/Python подтверждением
успешной Android-сборки.

## Бейджи и безопасность

Публичные данные расположены в `data/`:

- `badge_users.json` — выданные бейджи;
- `owner_users.json` — ID администраторов;
- `schemas/` — JSON Schema;
- `signatures/` — detached Ed25519-подписи;
- `keys/` — публичный ключ проверки.

Backend выдаёт и отзывает бейджи после подтверждения владельца через Telegram
бота. Изменённые JSON-файлы и подписи публикуются одним Git-коммитом.
Подробный протокол описан в [документации бейджей](docs/BADGES.md).

**Секреты нельзя коммитить в репозиторий.** Приватный Ed25519-ключ, Telegram
bot token, GitHub token и keystore должны храниться только в защищённом
хранилище секретов на сервере или в GitHub Actions Secrets. В репозитории
должен находиться только публичный ключ.

Для VPS-инсталляции см.
[инструкцию по развёртыванию backend](backend/DEPLOY_UBUNTU.md).

## Разработка

1. Создайте fork или отдельную рабочую ветку от `main`.
2. Вносите изменения небольшими логически завершёнными коммитами.
3. Перед отправкой изменений запускайте подходящие локальные тесты.
4. Для изменений в клиенте проверяйте не только overlay, но и совместимость
   с commit, закреплённым в `client/config.json`.
5. Для изменений данных бейджей обновляйте подписи согласованно с JSON.
   Не подменяйте проверку подписи простым сравнением хэшей.
6. Отправляйте Pull Request с описанием изменений и результатами проверок.

Не меняйте upstream pin, публичный ключ или формат подписанных данных
в одном изменении без описания миграции: это может сделать клиент
несовместимым с опубликованными данными или сервером.

## Документация и авторство

- [Архитектура](docs/ARCHITECTURE.md)
- [Бейджи](docs/BADGES.md)
- [Иконки приложения](docs/ICONS.md)
- [Правила использования Rust](docs/RUST.md)
- [Развёртывание backend](backend/DEPLOY_UBUNTU.md)
- [Авторы и upstream-проекты](CREDITS.md)
- [Лицензии сторонних компонентов](docs/LICENSES.md)

## Лицензия

Проект распространяется под **GNU GPL v3.0**. Полный текст находится
в [LICENSE](LICENSE). Учитывайте лицензии и требования об авторстве
upstream-проектов и сторонних зависимостей; подробности — в
[CREDITS.md](CREDITS.md) и [docs/LICENSES.md](docs/LICENSES.md).
