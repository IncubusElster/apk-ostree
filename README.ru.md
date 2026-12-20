# apk-ostree

[English](README.md)

Управление атомарными развёртываниями Alpine с APK, OSTree и OpenRC. Для сборки консольного клиента и отдельного процесса libostree в Alpine нужны Cargo, компилятор C, pkgconf, ostree-dev и glib-dev.

```sh
cargo test --locked -p apk-ostree
cargo build --locked --release -p apk-ostree
cc -Os rust/apps/apk-ostree/boot.c $(pkg-config --cflags --libs ostree-1) -o target/release/boot
```

Установите релизные файлы как `/usr/bin/apk-ostree` и `/usr/libexec/apk-ostree/boot`. [Рецепты Alcairn](https://github.com/IncubusElster/alcairn-aports) упаковывают их вместе со службой D-Bus, скриптами OpenRC, обёрткой APK и ежедневным заданием. Образ, подключение каналов и выпуск версий относятся к Alcard. Дополнительный пакет apk-ostree-oci поставляет импортёр из закреплённой версии bootc ostree-ext и зависит от skopeo и Cosign 3. Внешний код и изменения экспорта сохраняют условия MIT или Apache-2.0 и оба файла лицензий. Оригинальный код распространяется под GPL-3.0-or-later.

## Развёртывания

Клиент использует список libostree и порядок BLS. Первое опубликованное развёртывание загружается по умолчанию. У подготовленного дерева staged загрузочной записи ещё нет. Следующее опубликованное дерево того же stateroot служит резервом. Вспомогательный процесс читает конфигурацию по stateroot, контрольной сумме и serial. Для записи он блокирует sysroot и вызывает API развёртывания и очистки libostree. Команды `boot-config [INDEX] --json` и `kargs --deploy-index=INDEX` принимают индексы libostree. В скриптах используйте признаки `default`, `booted`, `rollback` и `factory_recovery`. Поле `menu_entry` сохранено для совместимости.

Выберите загрузчик libostree в образе. Cardputer использует U-Boot и сохраняет закреплённое дерево восстановления FAT, параметр версии и отдельный пробный запуск прошивки. Другие stateroot используют общий механизм BLS. Установку GRUB и взаимодействие с прошивкой предстоит проверить на целевой платформе.

Дескриптор `/usr/lib/apk-ostree/target.json` задаёт политику для `/usr/libexec/apk-ostree/platform-boot`. Значение false у `platform_boot_required` отключает адаптер. Значение true требует ABI 2. При отсутствии поля сохраняется прежнее автоопределение. Адаптер реализует `applicable` (0 или 77), `abi-version`, допускающую повтор операцию `prepare BASE DEPLOYMENT`, загрузочную `finish` и чтение JSON через `status`. При ошибке подготовки прошивки ОС может уже быть подготовлена. Устраните ошибку адаптера и повторите `system-update`.

## Registry и каналы OSTree

Управляемые каналы registry используют открытый ключ Cosign в `/usr/lib/apk-ostree/cosign.pub`. Cosign проверяет дайджест SHA-256 манифеста по ключу дистрибутива без журнала прозрачности. Обязательны аннотации `ostree.commit`, `org.opencontainers.image.version`, `org.alcairn.target`, `org.alcairn.architecture`, `org.alcairn.branch` и `org.alcairn.history`. Последняя содержит JSON-массив предыдущих версий, коммитов и необязательных дайджестов SHA-256 в шестнадцатеричной записи от новых к старым. Предок без дайджеста используется только для проверки преемственности.

```sh
apk-ostree system-update --releases
apk-ostree system-update --check
apk-ostree upgrade --download-only
apk-ostree upgrade --cache-only
apk-ostree rollback
```

При проверке загружаются только метаданные и файлы подписи. Для сравнения пакетов используйте `upgrade --preview`. Установка повторно проверяет тег, копирует образ по дайджесту и до публикации проверяет встроенную подпись Ed25519, привязку к ветке, устройство, архитектуру, версию и родителя. Локальные запросы применяются к новой базе и могут потребовать репозиториев APK. Команда `deploy VERSION` выбирает конкретный предыдущий выпуск. Команда `system-update` также выполняет подготовку через адаптер платформы. Явный вызов `rebase REMOTE:BRANCH` выбирает подписанный OSTree. При отказе registry автоматического обращения к этому серверу нет.

[Проверка сборки](tools/fixtures/ostree-compose.sh) и [гость KVM](tools/test-apk-ostree-kvm.py) требуют одноразовых сред Alpine. Перед запуском KVM установите соответствующий вспомогательный процесс загрузки. Проверки исходников не подтверждают работу в ВМ или на устройстве.
