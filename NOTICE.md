# Уведомления об авторских правах и лицензиях (NOTICE)

Русская версия NBT CarPlay 1.2.5, изменена 26 декабря 2026 г.: тексты переведены участником сообщества и доработаны esysmax, работа с автомобилем не изменена. Лицензия та же, GPL-3.0-only. Оригинальные условия лицензий, обязательные уведомления и разрешения авторов сохраняются без изменений; при расхождениях применяется оригинал NOTICE.en.md.

**NBT CarPlay** разработан и опубликован esysmax (<https://esysmax.com>) как бесплатный установщик. Основан на nbt-android-auto авторов JayJay3071, Valentin Radu, nanaisu: <https://github.com/JayJay3071/nbt-android-auto>.

## Установщик

- Это переписанный на Rust установщик проекта nbt-android-auto, исходный Python-установщик которого лицензирован по GPL-3.0-only. Поэтому программа распространяется по GNU General Public License версии 3 (только GPL-3.0-only); см. [LICENSE](LICENSE). Полный исходный код публикуется с каждой копией программы.
- Код `radxa/` (встроенный для настройки беспроводного моста), кроме `nbt-light.sh`, принадлежит Valentin Radu и распространяется по GPL-3.0-only из nbt-android-auto. В каждом файле сохранены собственные заголовки copyright и SPDX.
- `radxa/nbt-light.sh` написан esysmax для этого установщика, а не Valentin Radu (GPL-3.0-only, см. заголовок файла).
- `car-link/` (`car-link.exe`, клиентская часть удалённой установки) — собственный код esysmax для этого установщика, GPL-3.0-only, использующий только стандартную библиотеку Rust.
- Имя автора esysmax указано под заголовком окна и в разделе «О программе» со ссылкой на esysmax.com. Установщик бесплатен для всех, проверки лицензии нет. Значок (`icon/nbt-carplay.ico`, `icon/icon-64.rgba`) нарисован специально для него и тоже распространяется по GPL-3.0-only.

## Файл разблокировки NBT-SSH (встроенный, не GPL)

`unlock/NBT_SSH.BIN` — файл HU Tool для разблокировки NBT-SSH, встроенный без изменений для вкладки открытия SSH. Автор разрешил его включение и распространение: [notices/PERMISSION-hutool-nbt-ssh.txt](notices/PERMISSION-hutool-nbt-ssh.txt). Лицензия GPL-3.0 этой программы на него не распространяется; он остаётся работой своего автора.

## Пакет CarPlay (не является частью программы)

Программа не содержит пакета CarPlay / Android Auto. Если его ещё нет на компьютере, установщик скачивает официальный ZIP-релиз nbt-android-auto с GitHub:

- Релиз: <https://github.com/JayJay3071/nbt-android-auto/releases/tag/v2026.12.14>
- Файл: `NBT-AndroidAuto-Python-2026.12.14.zip`
- SHA256: `8d73e42c5c69e4403a22ba83c05d0fe87f92498b71c0b85ef2bce10c5dd96aea` (из SHA256SUMS.txt релиза).

Другие файлы отвергаются. Пакет устанавливается побайтно в исходном виде, без изменений и шифрования, с неизменными страницей About и уведомлениями. У пакета собственные лицензии: PolyForm Noncommercial License 1.0.0 для бинарного релиза, программы Valentin Radu по GPL-3.0-only с его Additional Permission for Binary Releases. `nbt_carplay` (с FAAD2) — GPL-3.0. См. LICENSE.md и NOTICE.md пакета.

## nbt-wireless (не является частью программы)

Для беспроводных CarPlay и Android Auto на классическом NBT используется nbt-wireless от aurimelisprojects (<https://github.com/aurimelisprojects/nbt-wireless>). Установщик берёт официальный ZIP из папки packages либо загружает его; другие файлы отвергаются.

- Релиз: <https://github.com/aurimelisprojects/nbt-wireless/releases/tag/v2026.12.25>
- Файл: `nbt-wireless-v2026.12.25.zip`
- SHA256: `54d71c44969eb1c65a31bf462a5a6c4a89fd1d69e4ad979a2ab0ad46037d6035`

Файлы передаются без изменений. `src/wireless.rs` устанавливает их на ГУ; он написан на Rust для данной программы, использует те же пути, настройки и порядок безопасных действий, что и `install.py` проекта, который не включён в программу. nbt-wireless лицензирован по PolyForm Noncommercial License 1.0.0 (<https://polyformproject.org/licenses/noncommercial/1.0.0>), некоторые части — GNU General Public License v3.0 (см. NOTICE проекта). Разрешено некоммерческое использование; для продажи программы либо продукта или услуги, содержащих или устанавливающих её, необходимо письменное разрешение автора.

## Android Auto для EntryNav2 (не часть программы)

Используется EntryNav2-Android-Auto от Jiraiya43 (<https://github.com/Jiraiya43/EntryNav2-Android-Auto>). При отсутствии на ПК скачивается официальный архив, другие файлы отвергаются.

- Релиз: <https://github.com/Jiraiya43/EntryNav2-Android-Auto/releases/tag/v1.1.0>
- Файл: `entrynav2-android-auto-1.1.0-armhf.tar`
- SHA256: `9711337d4fc6f60d81ceabf694b79ee559fe421959bcdba47de6998c62ce0145` (опубликована вместе с ним).

Устанавливается в неизменном виде по инструкции самого проекта. PolyForm Noncommercial License 1.0.0, © 2026 Jiraiya43: некоммерческое использование; коммерческое запрещено. См. LICENSE.md архива.

## Apple CarPlay для EntryNav2 (не часть программы)

Используется EntryNav2-CarPlay от Oğuz Karcan (<https://github.com/oguzkarcan/EntryNav2-CarPlay>). При отсутствии на ПК скачивается официальный архив, другие файлы отвергаются.

- Релиз: <https://github.com/oguzkarcan/EntryNav2-CarPlay/releases/tag/v0.4.3>
- Файл: `entrynav2-carplay-v0.4.3-armhf.tar.gz`
- SHA256: `05efaa655ad3395f3c2eecff8ef98f27475a1a405b438a9a903c4e1cd0c5f36d` (из SHA256SUMS релиза).

Передаётся без изменений; используются его собственные установщик и деинсталлятор. GNU General Public License v3.0 или более поздняя, за исключением платформенных файлов из EntryNav2-Android-Auto, оставшихся под PolyForm Noncommercial License 1.0.0; в целом не для коммерческого использования. См. LICENSE и THIRD_PARTY_NOTICES.md проекта.

> Required Notice: Copyright (c) 2026 Oğuz Karcan - EntryNav2-CarPlay
>
> Required Notice: Copyright (c) 2026 Jiraiya43 - EntryNav2 (EntryEvo) Android Auto

## NBT EVO CarPlay Advanced Settings (не часть программы)

Используется CarPlay Advanced Settings от st1ng (<https://github.com/st1ng/nbtevo-carplay-advanced>). Если пакета нет на компьютере, скачивается официальный ZIP, другие файлы отвергаются.

- Релиз: <https://github.com/st1ng/nbtevo-carplay-advanced/releases/tag/v1.5.3>
- Файл: `nbtevo-carplay-advanced.zip`
- SHA256: `3089b0a1e01ea14cfd2c3a678832042264180eac784efb360662fa062adcfd6c`

Установщик и файлы плагина передаются без изменений, установка выполняется собственным установщиком проекта. PolyForm Noncommercial License 1.0.0 (Required Notice: Copyright 2026 nbtevo-carplay-advanced contributors; parts Copyright (c) 2026 nanaisu - NBT-AAD): некоммерческое использование, коммерческое запрещено. См. LICENSE и NOTICE архива.

## Android Auto для NBT EVO (не часть программы)

Используется NBT-AAD от nanaisu (<https://github.com/Sq00ky/Supra-iDrive6-Android-Auto>). При отсутствии на ПК скачивается официальный пакет, другие файлы отвергаются.

- Релиз: <https://github.com/Sq00ky/Supra-iDrive6-Android-Auto/releases/tag/v1.9.134>
- Файл: `com.github.sq00ky.android-auto-1.9.134.nbtpkg`
- SHA256: `7d3238d7ca7259cd8eaf420bfd44aba3d7dd672e8796ffd3329f089b3a8ed84e`

Файлы передаются без изменений. NBT-AAD бесплатен и лицензирован по PolyForm Noncommercial License 1.0.0 (<https://polyformproject.org/licenses/noncommercial/1.0.0>): некоммерческое использование; продажа или включение в любой продаваемый комплект запрещены.

> Required Notice: Copyright (c) 2026 nanaisu - NBT-AAD (https://github.com/Sq00ky/Supra-iDrive6-Android-Auto)

## Android Auto для CIC (не часть программы)

Вкладка CIC записывает на USB-накопитель AAPlugin от josemalm32 (<https://github.com/josemalm32/bmw-cic-androidauto>). Он не входит в программу и её ZIP: при подготовке накопителя скачивается официальный релиз, другие файлы отвергаются.

- Релиз: <https://github.com/josemalm32/bmw-cic-androidauto/releases/tag/1.1.2>
- Файл: `AAPlugin-1.1.2-usb.zip`
- SHA256: `a313910725e2f279836c92a078ebedb55bd27a686c1a494a8ebc86f9ba64c9bc`

Файлы копируются без изменений, в том числе лицензии. Сертификат и ключ из ZIP (`AAHU.CRT`, `AAHU.KEY`) не покрываются лицензией (в NOTICE указано, что сертификат ГУ не включён): они не копируются, не сохраняются и не используются; пользователь добавляет собственные. AAPlugin распространяется по PolyForm Noncommercial License 1.0.0: некоммерческое использование; продажа или устройства и услуги установки, содержащие его, требуют письменного разрешения josemalm32. Включает mbed TLS 3.6.7 (Apache License 2.0).

> Required Notice: Copyright (c) 2026 josemalm32 (https://github.com/josemalm32)

## CarPlay для CIC (не часть программы)

Вкладка CIC записывает CarPlay из bmw-cic-mmi (<https://github.com/wdijahah/bmw-cic-mmi>) на USB. Он не входит в программу или её ZIP; при подготовке накопителя скачивается официальный релиз, другие файлы отвергаются.

- Релиз: <https://github.com/wdijahah/bmw-cic-mmi/releases/tag/2026.12.16>
- Файл: `cic_install-2026.12.16.zip`
- SHA256: `6199277b1ae6190f34f132b78c424fb382edde3bd5d58c75f1a4b37ddf956a34`
- Удаление CarPlay: `cic_cpl-recovery.zip` из релиза 2026.12.15, SHA256 `c6a4d290e61107c18681a9841e371773d49c28a1c8f2bf2184162ee658a45be0`.

Файлы копируются без изменений, включая лицензии. Ни ZIP, ни программа не содержат MFi identity; пользователь добавляет свою. CPPlugin, libcicplay и декодер c64avc лицензированы по GNU General Public License v3.0; `cicaalive` и `dspload` происходят из AAPlugin и остаются под PolyForm Noncommercial License 1.0.0 (Required Notice: Copyright (c) 2026 josemalm32). Меню установки (`INSTMENU`) — под той же лицензией PolyForm (Required Notice: Install menu by jmalm and scrypt_tokens). В NOTICE перечислены mbed TLS, lwIP и другие компоненты.

> Copyright (C) 2026 CPL-CIC_Plugin contributors

## Другие приложения сторонних авторов (не часть программы)

Каждый пакет — официальный релиз проекта, проверяемый по SHA256 и не изменяемый:

- HUD Plus от LeongKY (<https://github.com/LeongKY/HUD-Plus>), v1.0.9, `HUD-Plus-v1.0.9-Windows.zip`, SHA256 `5ece1e36d96655446b741fc7f219297c07b601b48f5c482a5954f19a7f5f2cbb`. Установка собственным скриптом релиза на ГУ (часть, которую отправляет `scripts/Install-F15HudPlus.ps1`), с теми же подстановками, что в скрипте. MIT License; плагин меню (`src/hudplus_plugin.cpp`, `libHUDPlus.so`) — PolyForm Noncommercial License 1.0.0.
  Required Notice: Copyright 2026 nbtevo-carplay-advanced contributors.
  Required Notice: Copyright (c) 2026 nanaisu - NBT-AAD (https://github.com/Sq00ky/Supra-iDrive6-Android-Auto).
- BoostDeck, ShiftDeck и Engine Fault Codes из EntryNav-Apps от CallMeLewis (<https://github.com/CallMeLewis/EntryNav-Apps>), v0.1.3, отдельные архивы `*-0.1.3-armhf.tar`, каждый устанавливается своим `setup.sh`. MIT License (Copyright (c) 2026 ID6 Apps contributors; полный текст в `packages/README.txt`).
- myNBT Apps Manager от Kammelleon (<https://github.com/Kammelleon/myNBT-iD4-Apps>), v1.3.3, `myNBT-Apps-Manager-1.3.3.exe`, SHA256 `98fdc67ecbdfbee21f0d97a0f4a2a3f12033a5815de39e3fa8bc69368cfd053e`. Не входит в ZIP; скачивается по нажатию кнопки и запускается без изменений, самостоятельно устанавливает приложения. GPL-3.0-only с условием указания авторства; его модули чтения содержат компонент PolyForm Noncommercial 1.0.0, поэтому релиз в целом только для некоммерческого использования.
  Required Notice: Copyright (c) 2026 nanaisu - NBT-AAD (https://github.com/Sq00ky/Supra-iDrive6-Android-Auto).
- ID6 Apps от CalgonDD (<https://github.com/CalgonDD/Custom-ID6-Apps>), v2.1.2, `ID6-App-Installer-Windows-x64.zip`, SHA256 `1cd04c79ca27ae0d0aa7b188797f2946ceb3a15e47aa913bc5f26d1ff2c475c8`. Не входит в ZIP; скачивается по нажатию кнопки, распаковывается без изменений рядом с приложением и запускается, самостоятельно устанавливает приложения. PolyForm Strict License 1.0.0 (бесплатно для личного использования; нельзя продавать, распространять копии или устанавливать за плату); сторонние лицензии находятся в его папке.
  Required Notice: Copyright (c) 2026 CalgonDD (https://github.com/CalgonDD/Custom-ID6-Apps).
- mgu Store от Robert Nisipeanu и IterioDev (<https://github.com/robertnisipeanu/mgu-store>), Windows-установщик `mgu-install-windows-x64.exe.gz` из релиза `installer` (опубликован 2026-11-01), SHA256 `ef2bd527c00336b33fc78b82ecb3d2605a77e8fbc8bfebb6cfe613109c147d3f`. Не входит в ZIP; скачивается по нажатию, распаковывается без изменений рядом с приложением и открывается в отдельном окне. Устанавливает Store, который устанавливает приложения на автомобиль из источников их авторов. GPL-3.0-or-later; сторонние компоненты перечислены в `THIRD_PARTY_NOTICES.md`.
- NBT-Evo SSH Unlocker от Xayanix (<https://github.com/Xayanix/nbt-evo-ssh-unlocker>), коммит `1791228bb5d8`, все три файла проверяются по SHA256 (`notices/PERMISSION-xayanix-nbt-evo-ssh-unlocker.txt`). Используется с разрешения автора, не входит в ZIP, скачивается по нажатию и запускается без изменений собственным лаунчером.
- MGU-SSH от cauliflowermossgrape (<https://github.com/cauliflowermossgrape/idrive7-8-ssh-root>), v1.4.1, `MGU-SSH-windows.zip`, SHA256 `104c8d6e495646c381cf2c9a54b2ef9fec92984cd69e740a1ed458b94bf41e84`. Не входит в ZIP; скачивается по нажатию, распаковывается без изменений рядом с приложением и запускается, самостоятельно открывает root SSH; сохранённые ключи остаются в собственной папке. The Unlicense (общественное достояние).

## Папка packages в ZIP-релизе

ZIP также включает вышеуказанные пакеты NBT, nbt-wireless, NBT EVO (два), EntryNav2 (два) и три архива EntryNav-Apps в отдельной папке `packages`. Каждый — официальный побайтно неизменённый релиз, SHA256 проверяется приложением, чтобы установка работала без интернета в машине. Они не являются частью программы и не покрываются её GPL: распространяются бесплатно для некоммерческого использования в соответствии с их лицензиями и всеми обязательными уведомлениями. В `packages/README.txt` перечислены проекты, лицензии и уведомления каждого пакета. Не продавайте их и не включайте в любые продаваемые комплекты.

## Уведомления исходных проектов (полностью без изменений; также в разделе About установщика)

Required Notice: Copyright (c) 2026 the NBT Android Auto contributors

Required Notice: Copyright (c) 2026 Valentin Radu <valentin.radu@valinet.ro>

Required Notice: Copyright (c) 2026 JayJay3071 and the NBT Android Auto contributors

Required Notice: Copyright (c) 2026 nanaisu - NBT-AAD (https://github.com/Sq00ky/Supra-iDrive6-Android-Auto)

Исходники компонентов GPL-3.0-only: <https://github.com/JayJay3071/nbt-android-auto>

Полный текст Additional Permission for Binary Releases от Valentin Radu сохранён без изменений в [notices/PERMISSION-valinet-binary-releases.txt](notices/PERMISSION-valinet-binary-releases.txt).
