# Сборка grapeGram

## Источник Android-кода

Сборка не клонирует произвольную ветку upstream. Источник задаётся в `client/config.json`:
- `base_repo` — upstream-репозиторий;
- `base_commit` — неизменяемый commit pin;
- `base_ref` — человекочитаемый ref.

Все сборочные workflow должны читать эти значения из одного файла. Не меняйте pin без проверки совместимости overlay и успешной Android-сборки.

## GitHub Actions

Основная сборка: `.github/workflows/build.yml`.

1. Python unit-тесты и проверка опубликованных Ed25519-подписей.
2. Rust tests для materializer, badge-tools, badge-service и проверка badge-jni.
3. Загрузка закреплённой upstream-базы с submodules.
4. Сборка Rust materializer и применение `client/overlay`.
5. Проверка package/application identity и grapeGram ресурсов.
6. Сборка подписанного release APK для `arm64-v8a`.
7. Проверка целостности и подписи APK, публикация artifact `grapeGram-signed`.

AAB не собирается. Release keystore и пароли берутся только из GitHub Actions Secrets. Не публикуйте их в репозитории или логах.

Дополнительные workflow:
- `.github/workflows/debug.yml` — debug APK;
- `.github/workflows/diag.yml` — диагностика Android resources;
- `.github/workflows/badge-data.yml` и `.github/workflows/data-verify.yml` — проверки данных и подписей;
- `.github/workflows/badges-sign.yml` — ручная owner-approved операция с environment `badge-admin`.

Все workflow сборки используют upstream pin из `client/config.json`, чтобы debug/diagnostic сборки не расходились с release.

## Локальные проверки

```bash
python3 -m unittest discover -s tests -v
python3 -m py_compile backend/server.py backend/bot_polling.py backend/admin_cli.py scripts/*.py
cargo test --release --manifest-path rust/materializer/Cargo.toml
cargo test --release --manifest-path rust/badge-tools/Cargo.toml
cargo test --release --manifest-path rust/badge-service/Cargo.toml
cargo check --release --manifest-path rust/badge-jni/Cargo.toml
```

Полная Android-сборка требует JDK 21, Android SDK/NDK/CMake, указанных в workflow, и значительного объёма диска и RAM. Успешные Rust/Python тесты сами по себе не подтверждают, что APK собирается или работает на устройстве.

## Предупреждения

CI использует `--warning-mode=all` и не отключает C/C++/Java/Kotlin предупреждения глобально. Предупреждения из upstream и сторонних Gradle-плагинов должны исправляться отдельно, если безопасно и без маскировки через `-w` или `-Xlint:-*`.
