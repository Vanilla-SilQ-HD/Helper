# Helper

[English](README.md) · [Сборки Windows](https://github.com/Vanilla-SilQ-HD/Helper/actions/workflows/build.yml) · [Релизы](https://github.com/Vanilla-SilQ-HD/Helper/releases)

Helper управляет профилями питания, вентиляторами, видеокартой, подсветкой и зарядкой ноутбуков ASUS. Приложение написано на Rust и запускается из одного файла в Windows x64.

<p align="center">
  <img src="../rust/docs/images/panel.png" width="36%" alt="Панель Helper и пользовательский профиль">
  <img src="../rust/docs/images/fans.png" width="62%" alt="График вентиляторов и лимиты мощности">
</p>

Окна учитывают масштаб, положение панели задач и свободное место на текущем мониторе. Длинные названия профилей открываются списком. В узких окнах элементы переносятся на новые строки, а остальные настройки доступны при прокрутке. На снимках показаны тестовые данные ASUS TUF Gaming F15.

## Первый запуск

1. Скачай `Helper-Windows-x64.zip` со [страницы релизов](https://github.com/Vanilla-SilQ-HD/Helper/releases). Для тестовой версии войди в GitHub, открой [успешную сборку](https://github.com/Vanilla-SilQ-HD/Helper/actions/workflows/build.yml) и скачай артефакт `Helper-Windows-x64`.
2. Распакуй архив в папку, где у тебя есть права на запись. Если скачан артефакт GitHub Actions, внутри него есть отдельный ZIP с программой и инструкцией.
3. Сохрани копию профилей. Закрой предыдущие экземпляры G-Helper и GHelper_Rust через значок в трее.
4. Запусти `Helper.exe`. Файл без цифровой подписи, поэтому Windows может показать предупреждение.

При запуске программа может применить сохранённые настройки питания, видеокарты и вентиляторов. Для доступа к прошивке нужен драйвер ASUS System Control Interface. Доступные функции зависят от модели ноутбука.

## Настройки и обновления

Существующие профили Rust остаются в `%APPDATA%\asus-laptop-control`. Если раньше ты использовал переносную конфигурацию, положи `asus-laptop-control.json` рядом с `Helper.exe`. При наличии обоих файлов первым читается `Helper.json`.

Переход с GHelper_Rust выполняется вручную. Дальше Helper сам проверяет стабильные выпуски в этом репозитории и спрашивает разрешение на установку. Для отключения проверок закрой приложение и укажи `"skip_updates": true` в активном файле настроек.

[Сборка из исходников](../rust/README.md) · [Проверка масштабирования](../rust/docs/high-dpi.md) · [Журнал изменений](../rust/CHANGELOG.md)

Проект основан на [Rust-версии medking82](https://github.com/medking82/g-helper) и [G-Helper от seerge](https://github.com/seerge/g-helper). Helper развивается независимо от ASUS и авторов исходных проектов. [Лицензия GPL-3.0](../rust/LICENSE) · [Авторы и компоненты](../rust/NOTICE).
