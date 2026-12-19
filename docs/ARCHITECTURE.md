# Архитектура

## База

Три проекта — форки одного и того же Telegram Android (`TMessagesProj`).
Cherrygram ближе к чистому Telegram + модуль `uz/unnarsx/cherrygram`,
exteraGram добавляет `com/exteragram/messenger/plugins`, exteraless —
`app/exteraless` (разрешения, AI, плеер, оформление) и Ayu-базу
(`com/radolyn/ayugram`).

**База зафиксирована:** `client/config.json` — `exteraless/exteraless` @ `996db78c7bba8c6fc4e33d85ede9db21141aa12a` (`v13.3.1`). Все сборочные workflow должны читать pin из этого файла, а не хранить отдельные SHA.
CI скачивает её и накладывает оверлей `client/overlay`. Причины:
1. Самая свежая по объёму кода (29 389 файлов против 15 517 / 16 678).
2. Уже содержит слой разрешений и аудита — фундамент безопасности.
3. Уже содержит AI-службу и M3-плеер.
4. Совместима с plugin SDK exteraGram (тот же `TMessagesProj`).

Cherrygram переносим модулем `uz/unnarsx/cherrygram` + правки в
`org/telegram/ui` (MainTabs, AppIconsSelectorCell). exteraGram — модулем
`com/exteragram/messenger/plugins`.

## Модули grapeGram

```
client/overlay/java/app/grapegram/ # Реальные Java-классы оверлея
rust/                    # Materializer, badge-tools, badge-service, JNI
data/                    # подписанные JSON бейджей
backend/                 # сервер выдачи бейджей
```

## Единый пункт настроек

В `org/telegram/ui/SettingsActivity` (и в `settings/utils/SettingsRegistry.java`
exteraless) добавляется **один** заголовок в позицию 0:

```
Настройки grapeGram  ->  GrapeSettingsActivity
```

Внутри — разделы внешнего вида, поведения, AI, плагинов, облака, credits и ссылок. Выбор иконки находится в настройках чатов, а не в appearance hub.
Оригинальные строки Telegram не двигаются и не удаляются — вставляется
только один `HeaderCell` сверху.

## Иконки (одна настройка, два входа)

`IconManager` хранит выбор в одном `SharedPreferences`-ключе
`grape_icon`. Оба экрана (grapeGram → Иконка и Telegram → Настройки чатов →
Иконка) читают/пишут этот ключ и вызывают `PackageManager.setComponentEnabledSetting`
для 9 `activity-alias`. См. `docs/ICONS.md`.

## Бейджи

Чтение: подписанный JSON из GitHub → проверка Ed25519 → кэш →
отрисовка по Telegram ID. Запись: только сервер (`backend/server.py`) с
challenge-подтверждением через бота. См. `docs/BADGES.md`.

## Производительность

Список чатов и сообщений не трогаем структурно: только хуки в уже
существующие точки. Тяжёлые операции (разбор плагинов, проверка подписей,
парсинг больших JSON) выносим в Rust/фон. Профилирование — только на
устройстве, результаты без замеров не заявляются.
