// NBT CarPlay - the click window: double-click the exe without arguments. Each button runs this same exe as the command line
// tool (hidden, --yes) and shows its output, so the window and PowerShell do exactly the same thing.
use eframe::egui::{self, Color32, RichText};
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const GREEN: Color32 = Color32::from_rgb(70, 190, 110);
const RED: Color32 = Color32::from_rgb(230, 80, 80);
const BLUE: Color32 = Color32::from_rgb(28, 105, 212);
const ORANGE: Color32 = Color32::from_rgb(235, 150, 60);

const TITLE: &str = "NBT CarPlay";
const ESYSMAX: &str = "https://esysmax.com";
const UPSTREAM: &str = "https://github.com/valinet/nbt-aacp";
const BASED_ON: &str = "На основе nbt-android-auto от JayJay3071, Valentin Radu и nanaisu";
/// The upstream notices, shown in full and unmodified on the About page (the permission's condition 3).
const REQUIRED_NOTICES: &str = "Required Notice: Copyright (c) 2026 the NBT Android Auto contributors\n\n\
Required Notice: Copyright (c) 2026 Valentin Radu <valentin.radu@valinet.ro>\n\n\
Required Notice: Copyright (c) 2026 JayJay3071 and the NBT Android Auto contributors\n\n\
Required Notice: Copyright (c) 2026 nanaisu - NBT-AAD (https://github.com/Sq00ky/Supra-iDrive6-Android-Auto)";
const PERMISSION: &str = include_str!("../notices/PERMISSION-valinet-binary-releases.txt");
const AMBER: Color32 = Color32::from_rgb(230, 170, 60);
const ENTRYNAV2: &str = "https://github.com/Jiraiya43/EntryNav2-Android-Auto";
const ENCARPLAY: &str = "https://github.com/oguzkarcan/EntryNav2-CarPlay";
const NBTEVO: &str = "https://github.com/st1ng/nbtevo-carplay-advanced";
const NBTAAD: &str = "https://github.com/Sq00ky/Supra-iDrive6-Android-Auto";
const HUDPLUS: &str = "https://github.com/LeongKY/HUD-Plus";
const EVOID4: &str = "https://github.com/cars-done/NBT-EVO-ID4-AACP";
const MYNBT: &str = "https://github.com/Kammelleon/myNBT-iD4-Apps";
const ID6APPS: &str = "https://github.com/CalgonDD/Custom-ID6-Apps";
const ADAPTER_CIC: &str = "https://www.tp-link.com/us/home-networking/usb-adapter/archer-t2ub-nano/";
const ADAPTER: &str = "https://www.tp-link.com/us/home-networking/usb-adapter/archer-t3u-nano/";
const BAVSSH: &str = "https://ssh.bavarian-aa.uk/";
const ENAPPS: &str = "https://github.com/CallMeLewis/EntryNav-Apps";
/// where to find esysmax.com: shown first on About
const SOCIAL: [(&str, &str); 4] = [
    ("YouTube @Esysmax", "https://www.youtube.com/@Esysmax"),
    ("Instagram @esysmax", "https://www.instagram.com/esysmax/"),
    ("TikTok @esysmax", "https://www.tiktok.com/@esysmax"),
    ("Вопросы в группе Telegram", "https://t.me/Esysmaxchat"),
];

/// the full step-by-step film (not a Short): the big button on About
const HOWTO_VIDEO: &str = "https://youtu.be/7GiHl3l1mt8";
/// someone does it for the user, remotely: KDR Coding (the owner's coding service)
const DONE_FOR_YOU: &str = "https://links.kdrcoding.com/";

/// The window icon (neutral, drawn for this app), 64 x 64 RGBA (made from the .ico by build.rs's helper, see icon/README).
fn icon() -> egui::IconData {
    egui::IconData { rgba: include_bytes!("../icon/icon-64.rgba").to_vec(), width: 64, height: 64 }
}

/// A link that opens in the browser; shows the address on hover.
fn link(ui: &mut egui::Ui, text: &str, url: &str) {
    if ui.link(text).on_hover_text(url).clicked() {
        let _ = crate::system_cmd("explorer.exe").arg(url).spawn();
    }
}

const UNCHANGED: &str = "Nothing was changed.";
const LIGHT_BLUE: Color32 = Color32::from_rgb(91, 156, 240); // text: readable on the dark page

/// Windows' own Segoe UI Semibold (set in `look`); the built-in font where it is missing
fn bold(text: &str, size: f32) -> RichText {
    RichText::new(text).size(size).strong().family(egui::FontFamily::Name("bold".into()))
}

/// the look of the window: dark always, Windows' own font, grey text that can be read
fn look(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);
    ctx.all_styles_mut(|s| {
        s.visuals.weak_text_color = Some(Color32::from_gray(168));
        s.text_styles.insert(egui::TextStyle::Small, egui::FontId::proportional(12.0));
    });
    let mut fonts = egui::FontDefinitions::default();
    let builtin = fonts.families[&egui::FontFamily::Proportional].clone(); // behind it: signs Segoe UI lacks
    let dir = PathBuf::from(std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into())).join("Fonts");
    for (family, file) in [(egui::FontFamily::Proportional, "segoeui.ttf"), (egui::FontFamily::Name("bold".into()), "seguisb.ttf")] {
        let mut names = builtin.clone();
        if let Ok(data) = std::fs::read(dir.join(file)) {
            fonts.font_data.insert(file.into(), Arc::new(egui::FontData::from_owned(data)));
            names.insert(0, file.into());
        }
        fonts.families.insert(family, names);
    }
    ctx.set_fonts(fonts);
}

/// where the newest version is: GitHub sends this address on to .../releases/tag/v1.2.3
const LATEST: &str = "https://github.com/kdrcoding/bmw-headunit-carplay/releases/latest";

#[derive(Clone, PartialEq, Debug)]
enum Update { Looking, UpToDate, New(String), NoAnswer }

/// what GitHub's answer says about this version; any other page (a hotel's Wi-Fi login) is no answer
fn update_from(address: &str, mine: &str) -> Update {
    let parts = |v: &str| v.split('.').map(|n| n.parse::<u32>().ok()).collect::<Option<Vec<_>>>().filter(|v| v.len() == 3);
    let Some(tag) = address.trim().strip_prefix(LATEST.trim_end_matches("latest")).and_then(|t| t.strip_prefix("tag/v")) else { return Update::NoAnswer };
    match (parts(tag), parts(mine)) {
        (Some(new), Some(old)) if new > old => Update::New(tag.to_string()),
        (Some(_), Some(_)) => Update::UpToDate,
        _ => Update::NoAnswer,
    }
}

/// Check for updates, and what came out of it
fn update_ui(ui: &mut egui::Ui, update: &Arc<Mutex<Update>>) {
    let now = update.lock().unwrap().clone();
    if let Update::New(v) = &now {
        link(ui, &format!("Вышла версия {v} (возможно, пока только на английском) — открыть"), LATEST);
        return;
    }
    if ui.add_enabled(now != Update::Looking, egui::Button::new("Проверить обновления")).clicked() {
        look_for_update(update, ui.ctx());
    }
    ui.label(RichText::new(match now {
        Update::Looking => "Поиск…",
        Update::NoAnswer => "GitHub не отвечает. Проверьте интернет.",
        _ => "Установлена последняя версия.",
    }).weak().size(12.0));
}

/// asks GitHub in the background; only the page is asked for, nothing about this PC or the car is sent
fn look_for_update(to: &Arc<Mutex<Update>>, ctx: &egui::Context) {
    *to.lock().unwrap() = Update::Looking;
    let (to, ctx) = (to.clone(), ctx.clone());
    std::thread::spawn(move || {
        let address = crate::test_hook("NBT_TEST_LATEST").or_else(|| {
            let out = crate::system_cmd(r"System32\curl.exe").args(["-fsS", "-o", "NUL", "-w", "%{redirect_url}", "--connect-timeout", "8", "--max-time", "15", LATEST])
                .stdin(Stdio::null()).output().ok()?;
            String::from_utf8(out.stdout).ok()
        });
        *to.lock().unwrap() = update_from(&address.unwrap_or_default(), env!("CARGO_PKG_VERSION"));
        ctx.request_repaint();
    });
}

/// About: esysmax.com and where to find us first, then who made what, then the licences (nbt-android-auto's
/// notice, permission and source link stay open: its permission asks for them in full on the About screen).
fn about(ui: &mut egui::Ui, update: &Arc<Mutex<Update>>) {
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(format!("NBT CarPlay {}", env!("CARGO_PKG_VERSION"))).strong().size(16.0));
                ui.label("Бесплатный установщик от");
                if ui.link(RichText::new("esysmax.com").size(16.0)).on_hover_text(ESYSMAX).clicked() {
                    let _ = crate::system_cmd("explorer.exe").arg(ESYSMAX).spawn();
                }
            });
            ui.horizontal_wrapped(|ui| {
                update_ui(ui, update);
            });
            ui.horizontal_wrapped(|ui| {
                let watch = egui::Button::new(RichText::new("Посмотреть видеоинструкцию").strong().color(Color32::WHITE)).fill(BLUE).min_size(egui::vec2(220.0, 34.0));
                if ui.add(watch).on_hover_text(HOWTO_VIDEO).clicked() {
                    let _ = crate::system_cmd("explorer.exe").arg(HOWTO_VIDEO).spawn();
                }
                let done = egui::Button::new(RichText::new("Нужна помощь? Установка удалённо").strong()).min_size(egui::vec2(220.0, 34.0));
                if ui.add(done).on_hover_text(DONE_FOR_YOU).clicked() {
                    let _ = crate::system_cmd("explorer.exe").arg(DONE_FOR_YOU).spawn();
                }
            });
            ui.horizontal_wrapped(|ui| {
                for (i, (name, url)) in SOCIAL.iter().enumerate() {
                    if i > 0 {
                        ui.label("·");
                    }
                    link(ui, name, url);
                }
            });
            ui.label(RichText::new("Copyright (C) 2026 esysmax.com. Бесплатно для всех, без лицензии и учётной записи. GPL-3.0-only, БЕЗ ГАРАНТИЙ. См. LICENSE.").weak());
        });
        ui.add_space(6.0);
        ui.label(RichText::new("Исправления и утилиты esysmax").strong());
        ui.label("Исправления контроллера iDrive и сервисов BMW · Создание и восстановление SD-карты · Wi-Fi · Удалённая установка · Проверка с кодом ошибки и рекомендациями");
        ui.add_space(6.0);
        ui.label(RichText::new("Авторы программ для автомобиля").strong());
        ui.label(RichText::new("Установщик сохраняет программы без изменений. Поддержите авторов звёздочкой на GitHub.").weak());
        egui::Grid::new("credits").num_columns(2).spacing([10.0, 3.0]).show(ui, |ui| {
            const EVO_SSH: &str = "https://github.com/Xayanix/nbt-evo-ssh-unlocker";
            for (unit, rows) in [
                ("NBT (iDrive 4)", &[
                    ("JayJay3071, Valentin Radu, nanaisu", "nbt-aacp — CarPlay, Android Auto, беспроводной режим", UPSTREAM),
                    ("Kammelleon", "myNBT iD4 Apps — приборы, таймер, перегрузки", MYNBT),
                    ("Автор HU Tool", "Файл NBT-SSH в разделе «Открыть SSH» с разрешения автора", ""),
                ][..]),
                ("NBT EVO (iDrive 5 / 6)", &[
                    ("st1ng", "Расширенные настройки CarPlay", NBTEVO),
                    ("nanaisu", "NBT-AAD: Android Auto", NBTAAD),
                    ("Xayanix", "NBT-Evo SSH Unlocker с разрешения автора", EVO_SSH),
                    ("Автор Bavarian SSH Client", "Bavarian SSH Client (бесплатно)", BAVSSH),
                    ("LeongKY", "HUD Plus", HUDPLUS),
                    ("Kordoff @ Cars Done", "NBT Evo ID4: Android Auto и CarPlay на iDrive 4", EVOID4),
                    ("CalgonDD", "ID6 Apps", ID6APPS),
                ][..]),
                ("EntryNav2", &[
                    ("Jiraiya43", "EntryNav2-Android-Auto", ENTRYNAV2),
                    ("Oğuz Karcan", "EntryNav2-CarPlay", ENCARPLAY),
                    ("CallMeLewis", "EntryNav-Apps: BoostDeck, ShiftDeck, Codes", ENAPPS),
                ][..]),
                ("iDrive 7 / 8 (MGU)", &[
                    ("cauliflowermossgrape", "MGU-SSH, idrive7-apps", IDRIVE7_APPS),
                    ("Robert Nisipeanu, IterioDev", "mgu Store, Maps on cluster", MGU_STORE),
                ][..]),
                ("CIC (iDrive 3)", &[
                    ("josemalm32", "AAPlugin: Android Auto", crate::cic::PROJECT),
                    ("Участники bmw-cic-mmi", "CPPlugin: Apple CarPlay", crate::cic::CPL_PROJECT),
                ][..]),
            ] {
                ui.label(RichText::new(unit).color(AMBER).strong());
                ui.end_row();
                for (who, what, url) in rows {
                    ui.label(RichText::new(*who).strong());
                    if url.is_empty() {
                        ui.label(*what);
                    } else {
                        link(ui, what, url);
                    }
                    ui.end_row();
                }
            }
        });
        ui.add_space(8.0);
        ui.label(RichText::new("Лицензии").strong());
        egui::CollapsingHeader::new("Установщик — GPL-3.0-only").id_salt("lic-self").show(ui, |ui| {
            ui.label("This installer is free software under the GNU General Public License version 3 (GPL-3.0-only); its source \
                comes with it. The packages it installs are not part of it: the download carries each project's official release \
                unchanged in its packages folder (or the app downloads it), checks its sha256, and installs it exactly as \
                released, under the package's own licences (PolyForm Noncommercial License 1.0.0, with GPL-3.0-only parts; \
                see packages/README.txt). Free for everyone; no licence or account needed.");
        });
        egui::CollapsingHeader::new("Головные устройства EntryNav2 — Android Auto").id_salt("lic-0").show(ui, |ui| {
            ui.label(format!("On an EntryNav2 head unit this installer puts EntryNav2-Android-Auto {} by Jiraiya43 on it: the project's \
                official release archive (from the packages folder, or downloaded), checked against its sha256, installed exactly as released with the \
                project's own steps. It is under its own licence, the PolyForm Noncommercial License 1.0.0: \
                Copyright (c) 2026 Jiraiya43, free for any noncommercial use; commercial use is not allowed.", crate::entrynav2::VERSION));
            link(ui, ENTRYNAV2, ENTRYNAV2);
        });
        egui::CollapsingHeader::new("NBT EVO — расширенные настройки CarPlay").id_salt("lic-1").show(ui, |ui| {
            ui.label(format!("On an NBT EVO head unit this installer puts CarPlay Advanced Settings {} by st1ng on it (full-screen \
                CarPlay, knob and touchpad, directions in the cluster and HUD). It does not activate CarPlay: CarPlay must already \
                work in the car. It is the project's official release zip, downloaded and \
                checked against its sha256, sent unchanged and installed by the project's own installer. It is under its own \
                licence, the PolyForm Noncommercial License 1.0.0: Copyright 2026 nbtevo-carplay-advanced contributors, free for \
                any noncommercial use; commercial use is not allowed.", crate::nbtevo::VERSION));
            link(ui, NBTEVO, NBTEVO);
        });
        egui::CollapsingHeader::new("EntryNav2 — Apple CarPlay").id_salt("lic-2").show(ui, |ui| {
            ui.label(format!("When Apple CarPlay is picked for an EntryNav2, this installer puts EntryNav2-CarPlay {} by Oğuz Karcan \
                on it: the project's official release archive (from the packages folder, or downloaded), checked against its sha256, installed exactly as \
                released by the project's own installer (it backs up every file it changes; Uninstall puts them back). It is \
                under the GNU General Public License v3.0 or later, except platform files derived from EntryNav2-Android-Auto, \
                which stay under the PolyForm Noncommercial License 1.0.0: not for commercial use as a whole.\n\
                Required Notice: Copyright (c) 2026 Oğuz Karcan - EntryNav2-CarPlay\n\
                Required Notice: Copyright (c) 2026 Jiraiya43 - EntryNav2 (EntryEvo) Android Auto", crate::encarplay::VERSION));
            link(ui, ENCARPLAY, ENCARPLAY);
        });
        egui::CollapsingHeader::new("NBT EVO — Android Auto").id_salt("lic-3").show(ui, |ui| {
            ui.label(format!("When Android Auto is picked for an NBT EVO, this installer puts NBT-AAD {} by nanaisu on it: the project's \
                official release package, downloaded from its GitHub release and checked against its sha256 and its own file list, \
                sent unchanged and installed with the steps of the project's install guide (Uninstall takes it off and puts the \
                firewall back as it was). It uses CarPlay's Wi-Fi, so CarPlay must already work in the car. NBT-AAD is free of \
                charge; it is under the PolyForm Noncommercial License 1.0.0 (https://polyformproject.org/licenses/noncommercial/1.0.0): \
                not for commercial use, never sold or bundled with anything sold.\n\
                Required Notice: Copyright (c) 2026 nanaisu - NBT-AAD (https://github.com/Sq00ky/Supra-iDrive6-Android-Auto)", crate::evoaa::VERSION));
            link(ui, NBTAAD, NBTAAD);
        });
        egui::CollapsingHeader::new("CIC — Android Auto").id_salt("lic-4").show(ui, |ui| {
            ui.label(format!("The CIC page puts AAPlugin {} or {} by josemalm32 on a USB stick: the project's official release zip, downloaded \
                from its GitHub release and checked against its sha256, every file copied unchanged; the CIC installs it by itself. \
                The certificate and key inside that zip are not the project's and not ours: they are never copied, kept or used. \
                Android Auto needs the user's own head-unit certificate. AAPlugin is under the PolyForm Noncommercial License 1.0.0: \
                free for any noncommercial use; selling it, or devices or installation services with it, needs josemalm32's written \
                permission. It includes mbed TLS (Apache License 2.0).\n\
                Required Notice: Copyright (c) 2026 josemalm32 (https://github.com/josemalm32)", crate::cic::VERSION, crate::cic::NEW_VERSION));
            link(ui, crate::cic::PROJECT, crate::cic::PROJECT);
        });
        egui::CollapsingHeader::new("CIC — Apple CarPlay").id_salt("lic-5").show(ui, |ui| {
            ui.label(format!("With Apple CarPlay picked, the CIC page puts CarPlay {} from bmw-cic-mmi on the USB stick: the project's \
                official release zip, downloaded from its GitHub release and checked against its sha256, every file copied unchanged. \
                CarPlay needs the user's own MFi identity; this app has none and never gives one. CPPlugin, libcicplay and the c64avc \
                decoder are under the GNU GPL v3.0; its cicaalive and dspload come from AAPlugin and stay under the PolyForm \
                Noncommercial License 1.0.0 (Required Notice: Copyright (c) 2026 josemalm32). The release's NOTICE lists mbed TLS, lwIP \
                and its other parts.\n\
                Copyright (C) 2026 CPL-CIC_Plugin contributors", crate::cic::CPL_VERSION));
            link(ui, crate::cic::CPL_PROJECT, crate::cic::CPL_PROJECT);
        });
        egui::CollapsingHeader::new("Другие приложения").id_salt("lic-more").show(ui, |ui| {
            ui.label(format!("HUD Plus {} by LeongKY (NBT EVO): the official release zip, checked against its sha256, installed by the \
                release's own head-unit script, every file unchanged. MIT License; its menu plugin (libHUDPlus.so) is under the PolyForm \
                Noncommercial License 1.0.0: not for commercial use.\n\
                Required Notice: Copyright 2026 nbtevo-carplay-advanced contributors\n\
                Required Notice: Copyright (c) 2026 nanaisu - NBT-AAD (https://github.com/Sq00ky/Supra-iDrive6-Android-Auto)\n\
                myNBT Apps Manager {} by Kammelleon (NBT): the official release, checked against its sha256 and opened unchanged; it \
                installs the apps itself. GPL-3.0, with a PolyForm Noncommercial part (Required Notice: Copyright (c) 2026 nanaisu - \
                NBT-AAD): not for commercial use as a whole.\n\
                ID6 Apps {} by CalgonDD (NBT EVO): its own installer, the official release, checked against its sha256 and opened \
                unchanged; it installs the apps itself. PolyForm Strict License 1.0.0: free for personal use, never sold, copied on \
                or installed for payment. Required Notice: Copyright (c) 2026 CalgonDD (https://github.com/CalgonDD/Custom-ID6-Apps)\n\
                BoostDeck, ShiftDeck and Engine Fault Codes {} by CallMeLewis (EntryNav-Apps, EntryNav2): each its official release \
                archive, checked against its sha256 and installed unchanged by its own setup.sh. MIT License.\n\
                mgu Store by Robert Nisipeanu and IterioDev (iDrive 7 / 8): its own installer ({}), the official release, checked \
                against its sha256 and opened unchanged in a window of its own; the Store then installs every app on the car itself, \
                from its authors' own sources (idrive7-apps by cauliflowermossgrape, MIT; idrive-apps by Robert Nisipeanu, \
                GPL-3.0-or-later; car-apps by IterioDev; idrive7-system-monitor by hexlay). mgu Store: GPL-3.0-or-later.\n\
                Bavarian SSH Client {} by its author (ssh.bavarian-aa.uk, NBT EVO): the official download, checked against the \
                sha256 on its page and opened unchanged. Free software: its author does not allow selling it or bundling it \
                with anything sold.\n\
                MGU-SSH {} by cauliflowermossgrape (idrive7-8-ssh-root, iDrive 7 / 8): its official release, checked against its \
                sha256 and opened unchanged; it turns root SSH on itself. The Unlicense (public domain).",
                crate::extras::HUD_VERSION, crate::extras::MYNBT_VERSION, crate::extras::ID6_VERSION, crate::extras::EN_VERSION, crate::extras::MGU_VERSION,
                crate::extras::BAV_SSH_VERSION, crate::extras::MGU_SSH_VERSION));
            for u in [HUDPLUS, MYNBT, ID6APPS, ENAPPS, MGU_STORE, IDRIVE7_APPS, BAVSSH] {
                link(ui, u, u);
            }
        });
        ui.add_space(8.0);
        ui.label(RichText::new("nbt-android-auto — полный текст уведомлений и разрешения").strong());
        ui.label(BASED_ON);
        ui.label("Исходники пакета CarPlay (компоненты GPL-3.0-only)");
        link(ui, UPSTREAM, UPSTREAM);
        ui.add(egui::Label::new(RichText::new(REQUIRED_NOTICES).monospace().size(12.0)).wrap());
        ui.add_space(6.0);
        ui.label(RichText::new("Дополнительное разрешение на распространение бинарных файлов").strong());
        ui.add(egui::Label::new(RichText::new(PERMISSION).monospace().size(12.0)).wrap());
    });
}

#[derive(Default)]
struct Shared {
    log: String,
    action: &'static str,
    running: bool,
    stop: bool, // Stop clicked: the card is not written further
    code: Option<i32>,
    car: Option<(String, u16)>, // head unit seen on the cable
    searched: bool,             // at least one search finished
    remote: Option<(String, u16, String)>, // remote install: the customer's car link (address, port, code)
    bad_code: bool,             // the car link refused the code
    cable: bool,                // nothing opened SSH, but the car answers on the ENET cable
    adapter: Option<std::net::Ipv4Addr>, // ... through a Wi-Fi ENET adapter or a router: the laptop's address from it
    incomplete_link: bool,
    job_car: Option<(String, u16)>, // the head unit the last job ran on: its kind is shown only while that one is connected
    packages: Option<usize>, // app packages on this laptop, checked (None: still looking)
}

/// every app's package onto this laptop while it has internet, so Install works in the car without; again every
/// minute until all are here (the laptop may go online later)
fn keep_packages(s: Arc<Mutex<Shared>>, ctx: egui::Context, dir: PathBuf) {
    std::thread::spawn(move || loop {
        let n = crate::prefetch(&dir);
        s.lock().unwrap().packages = Some(n);
        ctx.request_repaint();
        if n == crate::ALL_PACKAGES.len() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_secs(60));
    });
}

/// "100.101.102.103" or "host:port" (the car link listens on 2222 unless told otherwise)
fn remote_target(addr: &str, code: &str) -> Option<(String, u16, String)> {
    let (a, c) = (addr.trim(), code.trim());
    if a.is_empty() || a.contains(char::is_whitespace) || c.len() != 6 || !c.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let (h, p) = match a.rsplit_once(':') {
        Some((h, p)) => (h.to_string(), p.parse().ok()?),
        None => (a.to_string(), 2222),
    };
    if h.is_empty() || p == 0 { return None; }
    Some((h, p, c.to_string()))
}

struct App {
    update: Arc<Mutex<Update>>, // is a newer version out
    exe_dir: PathBuf,
    password: String,
    host_key: String,
    radxa_key: String,
    remember: bool,
    stick: (String, u32), // the stick an erase button named on its first click
    confirm: Option<&'static str>, // uninstall / reboot wait for a second click
    close_warned: bool,
    show_wifi_pw: bool,
    wifi_auto: bool, // the Radxa gets the Wi-Fi this laptop is on
    wifi_read: Option<std::sync::mpsc::Receiver<(Result<(String, String), String>, Vec<(String, String)>)>>, // being read
    wifi_saved: Vec<(String, String)>, // the Wi-Fis Windows knows, to pick from: no typing
    wifi_note: Option<String>, // why it could not be used
    card: Result<String, String>, // the SD card the next click erases, or why there is none
    show_password: bool,
    auto: Option<&'static str>, // NBT_GUI_TEST: click this button by itself, close when done (tests only)
    tab: u8, // the page: 0 the head unit in `group`, 1 NBT Wireless (Radxa), 2 About, 3 NBT Open SSH, 4 CIC, 5 Install for someone
    wifi: String,
    wifi_pw: String,
    remote_addr: String, // remote install: the customer's VPN address and the code their car-link window shows
    remote_code: String,
    s: Arc<Mutex<Shared>>,
    shot: Option<(PathBuf, bool, std::time::Instant)>, // NBT_GUI_SHOT: picture of the window (tests only): file, Remote install open, start
    shot_sent: bool,
    en_carplay: bool, // EntryNav2: install Apple CarPlay instead of Android Auto
    evo_aa: bool, // NBT EVO: Android Auto instead of CarPlay Advanced Settings
    unlock_file: String, // Open SSH: the user's own unlock file (empty = the built-in one)
    cic_cert: String, // CIC: the user's own Android Auto head-unit certificate (PEM)
    cic_pkey: String, // CIC: its private key (PEM)
    cic_update: bool, // CIC: CarPlay is on the car already
    cic_rhd: bool, // CIC CarPlay: a right-hand-drive car
    cic_new: bool, // CIC Android Auto: AAPlugin's newest release
    cic_carplay: bool, // CIC: Apple CarPlay (bmw-cic-mmi, the user's MFi identity) instead of Android Auto
    app_for: Option<Unit>, // the Apps list: the next install / uninstall is for this kind of head unit only
    app_id: Option<&'static str>, // the Apps list: one of the more apps (extras.rs) for the next install / uninstall
    group: Unit, // the Apps list shows this head unit's apps
    seen_unit: Option<Unit>, // the head unit the last Check found: the list follows it once
    unlock_then: Option<&'static AppEntry>, // Install on an NBT with SSH closed: open it with the stick, then this app
}

/// Install on a closed NBT, one flow: the stick's SSH (port 31) seen -> Make SSH permanent -> Install (also when the
/// permanent step could not be stored: Install works on port 31). SSH already on port 22 -> Install at once.
fn unlock_step(port: Option<u16>, running: bool, last: &str, done: bool) -> Option<&'static str> {
    match (running, port, last, done) {
        (true, ..) => None,
        (false, _, "ssh-open", true) => Some("install"),
        (false, Some(22), ..) => Some("install"),
        (false, Some(31), l, _) if l != "ssh-open" => Some("ssh-open"),
        _ => None,
    }
}

/// the password the command line tool would use first: password.txt, else the first line of known-passwords.txt
fn saved_password(dir: &PathBuf) -> String {
    ["password.txt", "known-passwords.txt"]
        .iter()
        .flat_map(|f| std::fs::read_to_string(dir.join(f)).unwrap_or_default().lines().map(|l| l.trim().to_string()).collect::<Vec<_>>())
        .find(|l| !l.is_empty() && !l.starts_with('#'))
        .unwrap_or_default()
}

/// a round status light (drawn: the built-in font has no bullet glyph)
fn dot(ui: &mut egui::Ui, c: Color32) {
    let (r, _) = ui.allocate_exact_size(egui::vec2(14.0, 14.0), egui::Sense::hover());
    ui.painter().circle_filled(r.center(), 6.0, c);
}

// Localize only the presentation. Keep the child process output and diagnostic log intact.
// Only rendered copies pass through this catalogue. Never feed them back to the log parser.
fn catalogue_ru() -> &'static [(&'static str, &'static str)] {
    static TABLE: std::sync::OnceLock<Vec<(&str, &str)>> = std::sync::OnceLock::new();
    TABLE.get_or_init(|| include_str!("gui_ru.tsv").lines()
        .filter_map(|line| line.split_once('\t')).collect())
}

fn render_ru(line: &str, pattern: &str, translation: &str) -> Option<String> {
    let mut parts = pattern.split('§').peekable();
    let mut rest = line.strip_prefix(parts.next()?)?;
    let mut output = translation.split('§');
    let mut result = String::from(output.next()?);
    while let Some(delimiter) = parts.next() {
        let value = if parts.peek().is_none() {
            let value = rest.strip_suffix(delimiter)?;
            rest = "";
            value
        } else {
            let (value, tail) = rest.split_once(delimiter)?;
            rest = tail;
            value
        };
        let value = match value {
            "yes" => "да", "no" => "нет", "works" => "работает",
            "installed" => "установлено", "not installed" => "не установлено",
            "not found" => "не найдено", "found" => "найдено",
            "not connected" => "нет связи", "not running" => "не запущено",
            "Writing" => "запись", "Checking" => "проверка", "Downloading" => "загрузка",
            "added" => "добавлено", "removed" => "удалено",
            "Link lost" => "Связь прервана",
            "the GLOVEBOX USB port" => "USB-порт бардачка",
            "the car's USB port" => "USB-порт автомобиля",
            _ => value,
        };
        result.push_str(value);
        result.push_str(output.next()?);
    }
    (rest.is_empty() && output.next().is_none()).then_some(result)
}

fn display_ru(line: &str) -> String {
    for (prefix, label) in [
        ("ERROR: ", "Ошибка — "), ("WHAT TO DO: ", "Что делать — "),
        ("RESULT: ", "Результат — "), ("TO DO: ", "Дальнейшие действия — "),
        ("To do: ", "Дальнейшие действия — "), ("- ", "• "),
    
    ] {
        if let Some(detail) = line.strip_prefix(prefix) {
            return format!("{label}{}", display_ru_inner(detail));
        }
    }
    display_ru_inner(line)
}

fn display_ru_inner(line: &str) -> String {
    if line.is_empty() { return String::new(); }
    if let Some(state) = line.strip_prefix("Wireless CarPlay: ") {
        let state = state.replace("does not start with the car", "автозапуск выключен")
            .replace("starts with the car", "автозапуск включён")
            .replace("not running", "не запущено").replace("running", "работает");
        return format!("Беспроводной CarPlay — {state}");
    }
    let table = catalogue_ru();
    if let Some((_, value)) = table.iter().find(|(key, _)| *key == line) {
        return (*value).to_owned();
    }
    if line.starts_with("same ") || line.starts_with("write ") {
        if let Some((verb, rest)) = line.split_once(' ') {
            if let Some((path, size)) = rest.strip_suffix(" bytes").and_then(|v| v.rsplit_once(' ')) {
                return format!("{} {} — {} байт", if verb == "same" { "Без изменений" } else { "Запись" }, path.trim(), size);
            }
        }
    }
    for &(key, ru) in table {
        if line.starts_with(key.split('§').next().unwrap_or("")) && key.contains('§') {
            if let Some(text) = render_ru(line, key, ru) { return text; }
        }
    }
    for (prefix, label) in [("SD card: ", "SD-карта — "), ("USB stick: ", "USB-накопитель — "),
        ("Payload damaged: ", "Пакет повреждён — "), ("Payload missing: ", "Пакет отсутствует — "),
        ("warning ", "Предупреждение — "), ("note ", "Примечание — ")] {
        if let Some(rest) = line.strip_prefix(prefix) {
            return format!("{label}{}", media_ru(message_ru(rest.trim_start())));
        }
    }
    message_ru(line).to_owned()
}

fn log_ru(log: &str) -> String {
    let code = log.lines().rev().find_map(|l| l.trim().strip_prefix("ERROR CODE: "));
    let hint = code.and_then(error_ru);
    let mut result = String::with_capacity(log.len());
    for line in log.split_inclusive('\n') {
        let text = line.trim();
        if text.is_empty() { result.push_str(line); continue; }
        result.push_str(&line[..line.len() - line.trim_start().len()]);
        let rendered = display_ru(text);
        if let Some((title, help)) = hint.filter(|_| text.starts_with("WHAT TO DO: ") || text.starts_with("ERROR: ")) {
            if text.starts_with("WHAT TO DO: ") && rendered.strip_prefix("Что делать — ") == text.strip_prefix("WHAT TO DO: ") {
                result.push_str("Что делать — ");
                result.push_str(help);
            } else if text.starts_with("ERROR: ") && rendered.strip_prefix("Ошибка — ") == text.strip_prefix("ERROR: ") {
                result.push_str("Ошибка — ");
                result.push_str(title);
                result.push_str(" (");
                result.push_str(text.trim_start_matches("ERROR: "));
                result.push(')');
            } else { result.push_str(&rendered); }
        } else { result.push_str(&rendered); }
        if line.ends_with('\n') { result.push('\n'); }
    }
    result
}

fn message_ru(message: &str) -> &str {
    const MESSAGES: &[(&str, &str)] = &[
        ("All good. Plug the phone", "Всё в порядке. Подключите телефон к штатному USB NBT и удерживайте BACK для запуска CarPlay или Android Auto."),
        ("All good. CarPlay Advanced", "Расширенные настройки CarPlay установлены. Откройте «Медиа/Радио» → CarPlay Advanced Settings. Если пункта нет, перезагрузите ГУ."),
        ("All good. Android Auto", "Android Auto установлен. Выберите «Медиа/Радио» → Android Auto → Start. При сбое подключения создайте пару заново."),
        ("All good. iDrive > Media > Android Auto", "Всё в порядке. В iDrive откройте «Медиа» → Android Auto → Start Android Auto. Для автозапуска включите Start automatically."),
        ("All good. iDrive > Media > Apple CarPlay", "В iDrive выберите «Медиа» → Apple CarPlay → USB cable instead of wireless, подключите iPhone и нажмите Start Apple CarPlay."),
        ("Android Auto is installed. Stick out", "Android Auto установлен. Замените флешку телефоном с кабелем передачи данных, откройте «Мультимедиа» → Android Auto. Если пункта нет, отключите разделение экрана CIC."),
        ("CarPlay is installed. Stick out", "CarPlay установлен. Извлеките флешку, выберите CD/Мультимедиа → CarPlay → Connect и подключите iPhone к USB бардачка. Если пункта нет, проверьте REMOTE_HMI = aktiv. Для B1003-500-0947B известна ошибка, ссылка приведена в подробностях."),
        ("CarPlay was not fully removed", "CarPlay удалён не полностью. Ещё раз подключите ту же флешку. Если не помогло, снова нажмите «Удалить CarPlay» с другой флешкой (USB 2.0, до 32 ГБ)."),
        ("CarPlay removed.", "CarPlay удалён. CIC перезапущен, кодировка сохранена."),
        ("This CIC's software is not supported", "Эта версия ПО CIC пока не поддерживается. Проверьте обновления программы."),
        ("Installed, but the CIC", "Установлено, но CIC не подтвердил REMOTE_HMI = aktiv. Без этой кодировки в CIC / HU_CIC пункт CarPlay не появится."),
        ("Nothing was installed yet", "Установка не выбрана. Через 2 минуты после включения зажигания вставьте флешку в USB бардачка и выберите Install CarPlay контроллером iDrive."),
        ("Installed, but the coding", "В CIC / HU_CIC включите REMOTE_HMI = aktiv, иначе Android Auto не появится в меню."),
        ("Installed, but without MFi", "Установлено без MFi. Для подключения iPhone выберите «Первая установка», добавьте certificate.p7b и identity.pk8, заново подготовьте флешку CIC и вставьте её в автомобиль."),
        ("There is no room left on this CIC", "На CIC нет места для плагина. Ничего не сломано, но повтор установки не поможет."),
        ("The installer did not finish", "Установка не завершена. Возможно, CIC выключили или флешку извлекли слишком рано. Заново подготовьте флешку в этой программе и вставьте её в автомобиль ещё раз. Если не помогло, возьмите другую флешку (USB 2.0, до 32 ГБ)."),
        ("The install stopped half way", "Установка прервана на середине. Заново подготовьте флешку в этой программе и вставьте её в автомобиль ещё раз. Если не помогло, возьмите другую флешку (USB 2.0, до 32 ГБ)."),
        ("The install failed.", "Сбой установки, подробности в отчёте CIC ниже. Заново подготовьте флешку в этой программе и вставьте её в автомобиль ещё раз. Если не помогло, возьмите другую флешку (USB 2.0, до 32 ГБ)."),
        ("The CIC ran the installer", "CIC запустил установщик. Отчёт ниже. Для C1A и C16A откройте «Мультимедиа» → Android Auto."),
        ("CarPlay Advanced Settings is not installed. Android", "Установлен Android Auto (NBT-AAD). Для расширенных настроек CarPlay сначала удалите Android Auto."),
        ("CarPlay Advanced Settings is not installed:", "Нажмите «Установить» для расширенных настроек CarPlay. CarPlay должен уже работать."),
        ("Android Auto is not installed. CarPlay", "Установлены расширенные настройки CarPlay. Для Android Auto сначала удалите их."),
        ("Android Auto is not installed:", "Android Auto не установлен. Нажмите «Установить» рядом с Android Auto."),
        ("Apple CarPlay is not installed:", "Apple CarPlay не установлен. Нажмите «Установить»."),
        ("Both are installed:", "Совместная работа приложений не проверена. Удалите одно из них."),
        ("loader missing:", "Загрузчик отсутствует. Повторите установку."),
        ("the restart guard started", "После трёх быстрых перезапусков защита отключила CarPlay. Отсоедините телефон, перезагрузите ГУ и подключите телефон после запуска iDrive."),
        ("the project is switched off", "Приложение отключено файлом disabled. Для включения повторите установку."),
        ("a newer install is waiting", "Установлено обновление. Перезагрузите ГУ."),
        ("CarPlay did not start", "CarPlay запускается после перезагрузки. Перезапустите ГУ."),
        ("iPhone not seen:", "iPhone не обнаружен. Используйте кабель передачи данных и штатный USB подлокотника без концентратора. Если порт занят флешкой HU Tool, сначала включите постоянный SSH. Разблокируйте iPhone и разрешите CarPlay в настройках экранного времени."),
        ("not set up yet:", "Нажмите «Настроить Radxa»."),
        ("not plugged into the NBT", "Radxa не подключена к NBT или NBT выключен. Используйте порт OTG на Radxa."),
        ("iDrive restarted three times", "После трёх перезапусков iDrive приложение отключено. Через 15 минут оно включится при запуске. Если сбой повторится, удалите приложение."),
        ("This laptop is not on Wi-Fi", "Ноутбук не подключён к Wi-Fi. Выберите или введите домашнюю сеть."),
        ("Windows does not give the password", "Windows не предоставила пароль сети. Введите параметры Wi-Fi вручную."),
        ("Type your home Wi-Fi.", "Введите параметры домашней сети Wi-Fi."),
        ("Stopped. Nothing was erased.", "Остановлено. Данные не стёрты."),
        ("Stopped. The card or stick", "Запись прервана. Windows пока не может прочитать носитель."),
        ("Nothing: the card is as it was", "Карта не изменена. Повторите создание карты. Загрузки сохранены."),
        ("Use it as a normal stick:", "Для обычного использования выберите «Восстановить носитель» в разделе Radxa. Для Radxa создайте карту заново."),
        ("Close this app. Unzip", "Закройте приложение, распакуйте весь архив в обычную папку и запустите «NBT-CarPlay-RU.exe» оттуда."),
        ("could not start (", "Не удалось запустить процесс. Подробности ниже."),
        ("Nothing was changed.", "Изменений нет."),
    ];
    MESSAGES.iter().find_map(|&(prefix, ru)| message.starts_with(prefix).then_some(ru)).unwrap_or(message)
}

fn media_ru(message: &str) -> &str {
    match message {
        s if s.starts_with("none found.") => "Носитель не найден. Вставьте SD-карту от 16 ГБ в картридер. Данные не стёрты.",
        s if s.starts_with("more than one card") => "Подключено несколько носителей. Оставьте только карту Radxa. Данные не стёрты.",
        s if s.starts_with("another program uses it") => "Носитель занят. Закройте окно Проводника и повторите попытку. Данные не стёрты.",
        s if s.starts_with("another card is in") => "Карта заменена. Проверьте носитель. Данные не стёрты.",
        s if s.starts_with("it does not hold") => "Записанные данные не сохраняются. Используйте другую карту.",
        _ => message,
    }
}

fn error_ru(code: &str) -> Option<(&'static str, &'static str)> {
    Some(match code {
        "E10" => ("SSH недоступен",
            "Проверьте ENET, зажигание и запуск iDrive. На штатном NBT SSH закрыт. См. «NBT — открыть SSH». Перезагрузка доступна без SSH."),
        "E11" => ("Нет подключения ENET",
            "Подключите ноутбук к OBD по ENET, включите зажигание и дождитесь запуска iDrive. Попробуйте другой кабель или USB-порт адаптера."),
        "E12" => ("Адрес ENET получен, автомобиль не отвечает",
            "Включите зажигание, проверьте, что кабель ENET плотно вставлен с обеих сторон, и дождитесь запуска iDrive. Попробуйте другой USB-порт адаптера или другой кабель."),
        "E13" => ("Нет ответа SSH через Wi-Fi или роутер",
            "Подключите сетевой порт ноутбука к OBD напрямую кабелем ENET, включите зажигание, дождитесь запуска iDrive и нажмите «Проверить»."),
        "E14" => ("ГУ не найдено по обычному адресу",
            "Выключите зажигание и дождитесь погасания экрана. Включите зажигание, дождитесь запуска iDrive и нажмите «Проверить». Проверьте доступность SSH."),
        "E15" => ("SSH закрыт на портах 22 и 31",
            "Для NBT следуйте шагам «NBT — открыть SSH». Некоторые версии требуют FeatureInstaller. Для NBT EVO и EntryNav2 нужна отдельная разблокировка SSH."),
        "E16" => ("Ошибка входа по SSH",
            "Проверьте пароль root от разблокировки SSH. Для NBT с флешкой выполните шаги 1–3 и оставьте флешку подключённой."),
        "E17" => ("Ключ SSH не соответствует ГУ",
            "Данные не отправлены. Проверьте автомобиль и замену ГУ. Сверьте ключ перед подключением."),
        "E18" => ("Соединение с ГУ прервано",
            "Проверьте кабель и зажигание, дождитесь запуска iDrive и нажмите ту же кнопку снова. Уже записанные данные сохраняются. Если SSH работает с флешки (порт 31) и сразу закрывает соединение, заново подготовьте её и повторите шаги 3 и 4 на странице «NBT — открыть SSH»."),
        "E19" => ("Не удалось перезагрузить ГУ",
            "Проверьте ENET и зажигание. Для ручного перезапуска удерживайте кнопку питания ГУ около 30 секунд до перезапуска экрана. Нет реакции? Заприте машину, уберите ключ на 10–30 минут, затем включите зажигание."),
        "E20" => ("Не обнаружен оригинальный NBT (iDrive 4)",
            "Пакет требует видеосистему и медиакомпоненты NBT. NBT EVO и EntryNav2 определяются автоматически. Через 2 минуты нажмите «Проверить»."),
        "E21" => ("Версия ПО ГУ не поддерживается",
            "Подождите 2 минуты и повторите проверку. Если ошибка повторится, подходящего приложения нет. Изменений нет."),
        "E22" => ("Неизвестный тип ГУ или SSH",
            "Подождите 2 минуты и нажмите «Проверить». Если ошибка повторится, проверьте наличие новой версии программы."),
        "E23" => ("Конфигурация ГУ не поддерживается",
            "Выполните действия из сообщения выше и повторите попытку. Изменений нет."),
        "E24" => ("Приложение предназначено для другого ГУ",
            "Нажмите «Проверить» и выберите приложение в разделе своего ГУ."),
        "E25" => ("CarPlay не работает на этом ГУ",
            "Сначала проверьте работу CarPlay с iPhone по кабелю или без него. Изменений нет."),
        "E26" => ("Приложение несовместимо с ПО ГУ",
            "Ничего не установлено. Выберите другое приложение."),
        "E27" => ("Неожиданный ответ ГУ",
            "Перезагрузите ГУ, дождитесь запуска iDrive и повторите попытку."),
        "E28" => ("Операция продолжается на ГУ",
            "Не перезагружайте и не выключайте ГУ, не нажимайте «Установить». Оставьте зажигание включённым, через 2 минуты нажмите «Проверить»."),
        "E29" => ("Ошибка копирования или проверки файлов",
            "Выполните действия из сообщения выше, затем снова нажмите ту же кнопку."),
        "E30" => ("ГУ отклонило запись",
            "Повторите попытку. При повторной ошибке перезагрузите ГУ и дождитесь запуска iDrive."),
        "E31" => ("Недостаточно места или запись запрещена",
            "Перезагрузите ГУ, дождитесь запуска iDrive и повторите попытку. При нехватке места удалите ненужное дополнение."),
        "E32" => ("Не удалось завершить установку приложения",
            "Следуйте указаниям в подробностях. После перезагрузки ГУ нажмите «Проверить». Повторите установку только при отсутствии приложения. При повторном сбое удалите его."),
        "E33" => ("Пакет отсутствует, повреждён или не прошёл проверку",
            "Подключите ноутбук к интернету и повторите попытку для загрузки и проверки официального пакета. В автомобиль ничего не отправлено."),
        "E34" => ("ГУ отклонило настройку SSH",
            "Оставьте флешку подключённой, перезагрузите ГУ, дождитесь запуска iDrive и снова нажмите «Постоянный SSH». Установка доступна через порт 31."),
        "E35" => ("Постоянный SSH недоступен",
            "Записи не было. Для CarPlay оставьте флешку в ГУ и нажмите «Установить». Сохраните флешку для следующей установки."),
        "E36" => ("Не удалось восстановить онлайн-сервисы BMW",
            "Если SSH отвечает на порту 31, сначала включите постоянный SSH, извлеките флешку, закройте автомобиль и дайте ему уснуть примерно на 15 минут. Когда вверху будет порт 22, снова нажмите «Исправить». Если порт 22 уже открыт, перезагрузите ГУ и повторите один раз. Если не помогло, это ГУ не принимает исправление, CarPlay работает и без него."),
        "E37" => ("Сначала требуется проводной CarPlay",
            "Включите постоянный SSH, извлеките флешку, дождитесь сна автомобиля. Установите CarPlay + Android Auto, подключитесь кабелем, отключите Maintain Bluetooth, перезагрузите ГУ и подождите минуту. Установите беспроводной режим и замените кабель адаптером. Нажмите «Пробный запуск»."),
        "E38" => ("Ошибка беспроводного режима",
            "Выполните действия из сообщения выше, затем снова нажмите ту же кнопку."),
        "E39" => ("Операция отменена или недоступна",
            "Если вы сами отменили операцию, ничего не изменено. Иначе выполните действия из сообщения выше и снова нажмите ту же кнопку."),
        "E40" => ("Ошибка подготовки USB-накопителя",
            "Выполните действия из сообщения выше, затем снова нажмите ту же кнопку. Подготовка стирает флешку."),
        "E41" => ("Нет доступа к файлу или диску",
            "Подключите носитель заново, проверьте защиту от записи и свободное место. Распакуйте архив в обычную папку, закройте другие окна программы."),
        "E42" => ("Windows не запустила программу",
            "Полностью распакуйте архив в обычную папку и повторите запуск. Проверьте запрос Windows."),
        "E43" => ("Для утилиты требуется Python",
            "Установите Python 3 по указанию из сообщения выше и снова откройте утилиту."),
        "E44" => ("У mgu Store вышел новый установщик",
            "Нажмите «Проверить обновления» и установите новую версию NBT CarPlay, затем повторите попытку. Новой версии ещё нет? Установите Store со страницы автора: github.com/robertnisipeanu/mgu-store. В автомобиль ничего не отправлено."),
        "E50" => ("Ошибка CIC или файлов сертификата",
            "Выполните действия из сообщения выше. Другие ответы — в разделе «Частые вопросы» на странице CIC."),
        "E60" => ("Radxa не найдена",
            "Wi-Fi записывается на карту до первого запуска Radxa, позже его здесь не добавить. Вставьте карту в ноутбук, введите Wi-Fi, нажмите «Создать SD-карту» и верните карту в Radxa. Ноутбук должен быть в той же сети (при точке доступа телефона подключите к ней и ноутбук)."),
        "E61" => ("Неверный образ системы Radxa",
            "Вставьте карту в ноутбук, нажмите «Создать SD-карту» и повторите шаги 2 и 3."),
        "E62" => ("Ошибка SD-карты или настройки Radxa",
            "Выполните действия из сообщения выше, затем снова нажмите ту же кнопку."),
        "E70" => ("Ошибка удалённого подключения",
            "Проверьте окно car-link, адрес VPN и текущий шестизначный код клиента."),
        "E99" => ("Операция не завершена",
            "Повторите попытку. Если не помогло, перезагрузите ГУ и дождитесь запуска iDrive. Затем проверьте версию программы и перезапустите ноутбук. При циклической перезагрузке ГУ прекратите установку и удалите последнее приложение."),
        _ => return None,
    })
}

/// one more line for Details; a percentage takes the place of the one before it
fn push_line(log: &mut String, line: &str) {
    if line.starts_with("  card ") {
        let at = log.trim_end_matches('\n').rfind('\n').map_or(0, |i| i + 1);
        if log[at..].starts_with("  card ") {
            log.truncate(at);
        }
    }
    log.push_str(line);
    log.push('\n');
}

/// install progress from the tool's own lines: "Package X, N files" then one "write"/"same" line per file
fn progress(log: &str) -> Option<f32> {
    // Make SD card: "  card Writing 35%"
    if let Some(l) = log.lines().last().and_then(|l| l.strip_prefix("  card ")) {
        return l.rsplit(' ').next()?.strip_suffix('%')?.parse::<f32>().ok().map(|p| (p / 100.0).min(1.0));
    }
    let total: f32 = log.lines().find_map(|l| l.strip_prefix("Package ")?.rsplit_once(", ")?.1.strip_suffix(" files")?.parse().ok())?;
    let done = log.lines().filter(|l| l.starts_with("  write ") || l.starts_with("  same ")).count() as f32;
    Some((done / total.max(1.0)).min(1.0))
}

/// look for the head unit every few seconds while nothing runs (a TCP hello on 22/31, nothing written)
fn watch_car(s: Arc<Mutex<Shared>>, ctx: egui::Context) {
    std::thread::spawn(move || loop {
        let (paused, remote) = { let g = s.lock().unwrap(); (g.running || g.incomplete_link, g.remote.clone()) };
        if !paused {
            let mut bad_code = false;
            let found = if let Some((h, p, code)) = &remote {
                match crate::hello_code(h, *p, Some(code)) {
                    Some(b) if &b == b"SSH-" => Some((h.clone(), *p)),
                    Some(b) => { bad_code = &b == b"NBTL"; None }
                    None => None,
                }
            } else {
                let hosts = crate::car_hosts(); // NBT / NBT EVO address, the EntryNav2 one, then the cable's neighbours
                hosts.iter().find_map(|h| [22u16, 31].into_iter().find(|&p| crate::ssh_answers(h, p)).map(|p| (h.clone(), p)))
            };
            let cable = found.is_none() && remote.is_none() && crate::cable_up();
            let adapter = if cable { crate::adapter_address() } else { None };
            let mut g = s.lock().unwrap();
            if !g.running && !g.incomplete_link && g.remote == remote {
                g.cable = cable;
                g.adapter = adapter;
                g.bad_code = bad_code;
                // unplugged or another car: the last job's head unit kind is not this one's any more
                if found.is_none() || found != g.car {
                    g.job_car = None;
                }
                g.car = found;
                g.searched = true;
            }
            drop(g);
            ctx.request_repaint();
        }
        let found = s.lock().unwrap().car.is_some();
        std::thread::sleep(Duration::from_secs(if found { 10 } else { 3 }));
    });
}

impl App {
    fn start(&mut self, action: &'static str, ctx: &egui::Context) {
        self.card = Ok(String::new());
        self.confirm = None;
        let app_for = self.app_for.take(); // one job only: a later Check or Reboot is for any head unit
        let app_id = self.app_id.take();
        let (en_carplay, evo_aa) = (std::mem::take(&mut self.en_carplay), std::mem::take(&mut self.evo_aa)); // one job only too
        let radxa = action.starts_with("radxa");
        let remote = remote_target(&self.remote_addr, &self.remote_code);
        let stick = action.starts_with("cic") || matches!(action, "ssh-stick" | "stick-normal" | "off-stick");
        if !radxa && !stick && remote.is_none() && self.link_requested() { return; }
        let car = {
            let mut g = self.s.lock().unwrap();
            if g.running {
                return; // one job at a time
            }
            g.log.clear();
            g.action = action;
            g.running = true;
            g.stop = false;
            g.code = None;
            if g.remote == remote { g.car.clone() } else { None }
        };
        let car = match (&remote, car) {
            (Some((h, p, _)), _) => Some((h.clone(), *p)), // always the car link: its own error text if it does not answer
            (None, c) => c,
        };
        self.s.lock().unwrap().job_car = car.clone();
        let mut cmd = Command::new(std::env::current_exe().unwrap_or_else(|_| self.exe_dir.join("NBT-CarPlay.exe")));
        cmd.arg(action).arg("--yes");
        let app_job = matches!(action, "install" | "uninstall");
        if en_carplay && app_job {
            cmd.arg("--carplay"); // only an EntryNav2 reads it
        }
        if evo_aa && app_job {
            cmd.arg("--android-auto"); // only an NBT EVO reads it
        }
        if let (Some((h, p)), false) = (car, radxa) {
            cmd.args(["--host", &h, "--port", &p.to_string()]); // already found: no second search
        }
        if radxa {
            // a Radxa at a fixed address (tests, or a board the search cannot see)
            if let Ok(h) = std::env::var("NBT_RADXA_HOST") {
                cmd.args(["--host", &h, "--port", &std::env::var("NBT_RADXA_PORT").unwrap_or_else(|_| "22".into())]);
            }
        }
        if let Some(u) = app_for.filter(|_| matches!(action, "install" | "uninstall")) {
            cmd.args(["--for", u.arg()]); // the job refuses another kind of head unit before sending anything
        }
        if let Some(a) = app_id.filter(|_| matches!(action, "install" | "uninstall")) {
            cmd.args(["--app", a]);
        }
        if action == "ssh-stick" {
            cmd.arg("--format"); // the app makes the stick ready (erases it, FAT32); the button asked twice first
            if !self.unlock_file.trim().is_empty() {
                cmd.args(["--file", self.unlock_file.trim().trim_matches('"')]);
            }
        }
        if matches!(action, "cic-stick" | "cic-result") && self.cic_carplay {
            cmd.arg("--carplay");
            if action == "cic-stick" && self.cic_rhd {
                cmd.arg("--rhd");
            }
        }
        if action == "cic-stick" && !self.cic_carplay && self.cic_new {
            cmd.arg("--newest");
        }
        if matches!(action, "cic-remove" | "cic-update") {
            cmd.arg("--format"); // the button asked twice first
        }
        if action == "cic-stick" {
            cmd.arg("--format"); // the button asked twice first
            // only the boxes filled in: one of the two alone gets the job's own "give both files" answer
            if !self.cic_cert.trim().is_empty() {
                cmd.args(["--cert", self.cic_cert.trim().trim_matches('"')]);
            }
            if !self.cic_pkey.trim().is_empty() {
                cmd.args(["--key", self.cic_pkey.trim().trim_matches('"')]);
            }
        }
        if matches!(action, "radxa-make" | "stick-normal") {
            cmd.arg("--format"); // the button asked twice first
        }
        if matches!(action, "radxa-sd" | "radxa-make") {
            cmd.args(["--wifi", self.wifi.trim()]).env("NBT_WIFI_PASSWORD", &self.wifi_pw);
        }
        cmd.current_dir(&self.exe_dir).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
        if !self.password.is_empty() && !radxa {
            cmd.env("NBT_PASSWORD", &self.password);
        }
        // an SSH key given is checked before the password is sent; none: the job takes the head unit's and shows it
        let key = if radxa { self.radxa_key.trim() } else { self.host_key.trim() };
        if key.is_empty() {
            cmd.env_remove("NBT_HOST_KEY");
        } else {
            cmd.env("NBT_HOST_KEY", key);
        }
        if self.remember {
            cmd.env("NBT_REMEMBER", "1"); // saved by the job once it logged in with it: a typo never replaces a good one
        } else {
            cmd.env_remove("NBT_REMEMBER");
        }
        match (&remote, radxa) {
            (Some((_, _, code)), false) => { cmd.env("NBT_LINK_CODE", code); }
            _ => { cmd.env_remove("NBT_LINK_CODE"); }
        }
        let history = self.exe_dir.join("nbt-aa-history.txt");
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }
        let s = self.s.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let mut child = match cmd.spawn() {
                Ok(c) => c,
                Err(e) => {
                    let mut g = s.lock().unwrap();
                    g.log.push_str(&format!("ERROR: could not start ({e})\nWHAT TO DO: Close this app. Unzip the whole download into a normal folder (Desktop or Documents), start NBT-CarPlay.exe from there and click again.\n"));
                    g.running = false;
                    g.code = Some(1);
                    return;
                }
            };
            let pump = |r: Box<dyn std::io::Read + Send>| {
                let (s, ctx) = (s.clone(), ctx.clone());
                std::thread::spawn(move || {
                    for line in BufReader::new(r).lines().map_while(Result::ok) {
                        push_line(&mut s.lock().unwrap().log, &line);
                        ctx.request_repaint();
                    }
                })
            };
            let a = pump(Box::new(child.stdout.take().unwrap()));
            let b = pump(Box::new(child.stderr.take().unwrap()));
            let mut stopped = false;
            let code = loop {
                match child.try_wait() {
                    Ok(None) => {}
                    end => break end.ok().flatten().and_then(|st| st.code()).unwrap_or(1),
                }
                if !stopped && s.lock().unwrap().stop {
                    stopped = true;
                    // the job and its download; the card writer (administrator) sees that the job is gone and stops by itself
                    let _ = crate::system_cmd(r"System32\taskkill.exe").args(["/PID", &child.id().to_string(), "/T", "/F"]).stdout(Stdio::null()).stderr(Stdio::null()).status();
                    let _ = child.kill();
                }
                std::thread::sleep(std::time::Duration::from_millis(100));
            };
            let _ = (a.join(), b.join());
            let mut g = s.lock().unwrap();
            if stopped {
                let _ = std::fs::remove_file(crate::sdcard::notes_file(child.id())); // it can hold the Wi-Fi
                let begun = g.log.lines().any(|l| l.starts_with("  card Writing") || l.starts_with("  card Checking"));
                push_line(&mut g.log, if !begun { "ERROR: Stopped. Nothing was erased.\nWHAT TO DO: Nothing: the card is as it was. Make SD card starts again; what was downloaded is kept." } else { "ERROR: Stopped. The card or stick is not finished: Windows cannot read it now.\nWHAT TO DO: Use it as a normal stick: NBT Wireless (Radxa) page > Make it normal again. For the Radxa: Make SD card again." });
            }
            g.running = false;
            g.code = Some(code);
            // every job kept on the laptop: a remote helper who lost the connection reads what happened
            let entry = format!("\n===== {} UTC  {}  exit {code}\n{}", utc_now(), g.action, g.log);
            // the history stays small: past 1 MB only the newest half is kept
            if std::fs::metadata(&history).map(|m| m.len() > 1 << 20).unwrap_or(false) {
                if let Ok(old) = std::fs::read(&history) {
                    let _ = std::fs::write(&history, &old[old.len() - (512 << 10)..]);
                }
            }
            if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&history) {
                use std::io::Write;
                let _ = f.write_all(entry.as_bytes());
            }
            ctx.request_repaint();
        });
    }

    fn erases(&self) -> String {
        format!("Стереть {}? Нажмите ещё раз", self.stick.0)
    }

    /// looked at on both clicks: another stick since the first one asks again
    fn erase_click(&mut self, action: &'static str, ctx: &egui::Context) {
        let now = crate::sshopen::stick_now();
        if self.confirm == Some(action) && now == self.stick {
            self.start(action, ctx);
        } else {
            self.confirm = Some(action);
            self.stick = now;
        }
    }

    fn link_requested(&self) -> bool {
        !self.remote_addr.trim().is_empty() || !self.remote_code.trim().is_empty()
    }

    fn radxa_ui(&mut self, ui: &mut egui::Ui, running: bool, ctx: &egui::Context) {
        ui.label("Беспроводной CarPlay через Radxa ZERO 3W в USB-порту NBT. Один раз выполните шаги 1–4 дома. Нужны Radxa, SD-карта от 16 ГБ, картридер и кабель USB-C для передачи данных. Сначала проверьте проводной CarPlay с iPhone.");
        ui.hyperlink_to("Пошаговое руководство", "https://github.com/kdrcoding/bmw-headunit-carplay#wireless-with-a-radxa-zero-3w-step-by-step");
        let step = |ui: &mut egui::Ui, n: &str, text: &str| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(n).strong().color(BLUE).size(16.0));
                ui.label(text);
            });
        };
        ui.add_enabled_ui(!running, |ui| {
            egui::Frame::group(ui.style()).inner_margin(10.0).show(ui, |ui| {
                ui.set_width(ui.available_width());
                step(ui, "1", "Вставьте SD-карту в ноутбук и извлеките остальные USB-накопители. Для первой настройки Radxa нужен домашний Wi-Fi.");
                if ui.checkbox(&mut self.wifi_auto, "Wi-Fi ноутбука").changed() {
                    self.wifi_note = None;
                    self.wifi.clear();
                    self.wifi_pw.clear();
                }
                if self.wifi_auto && self.wifi.is_empty() && self.wifi_read.is_none() {
                    let (tx, rx) = std::sync::mpsc::channel();
                    let ctx = ctx.clone();
                    std::thread::spawn(move || {
                        let _ = tx.send((crate::wifi::this_laptop(), crate::wifi::saved()));
                        ctx.request_repaint();
                    });
                    self.wifi_read = Some(rx);
                }
                if let Some(Ok(r)) = self.wifi_read.as_ref().map(|rx| rx.try_recv()) {
                    self.wifi_read = None;
                    self.wifi_saved = r.1;
                    match r.0 {
                        _ if !self.wifi_auto => {} // unticked meanwhile: only the list
                        Ok(w) => (self.wifi, self.wifi_pw) = w,
                        Err(e) => (self.wifi_auto, self.wifi_note) = (false, Some(e)), // the boxes open: typed by hand
                    }
                }
                if let Some(n) = &self.wifi_note {
                    ui.colored_label(AMBER, display_ru(n));
                }
                egui::Grid::new("wifi").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
                    if !self.wifi_auto && !self.wifi_saved.is_empty() {
                        ui.label("Сети на ноутбуке");
                        egui::ComboBox::from_id_salt("wifi-saved").width(240.0).selected_text("Выберите домашнюю сеть").show_ui(ui, |ui| {
                            for (name, pw) in &self.wifi_saved {
                                if ui.selectable_label(self.wifi == *name, name).clicked() {
                                    (self.wifi, self.wifi_pw) = (name.clone(), pw.clone());
                                    self.wifi_note = None;
                                }
                            }
                        });
                        ui.end_row();
                    }
                    ui.label("Имя сети Wi-Fi");
                    ui.add_enabled_ui(!self.wifi_auto, |ui| field(ui, &mut self.wifi, if self.wifi_auto { "looking..." } else { "" }, 240.0));
                    ui.end_row();
                    ui.label("Пароль Wi-Fi");
                    secret(ui, &mut self.wifi_pw, "", 240.0, &mut self.show_wifi_pw);
                    ui.end_row();
                });
                if !self.wifi_auto && !self.wifi.trim().is_empty() && !self.wifi_saved.is_empty() && !self.wifi_saved.iter().any(|(n, _)| n == self.wifi.trim()) {
                    ui.colored_label(AMBER, "Ноутбук не знает эту сеть. Укажите точное имя домашней сети Wi-Fi, иначе Radxa не подключится.");
                }
                step(ui, "2", "Создание SD-карты включает загрузку системы Radxa (1,4 ГБ один раз), проверку и запись с настройками Wi-Fi. Разрешите запуск программы в Windows. Запрос форматирования карты отмените.");
                ui.horizontal_wrapped(|ui| {
                    let known = !self.wifi_auto || self.wifi_read.is_none(); // not while the Wi-Fi is still looked up
                    let armed = self.confirm == Some("radxa-make");
                    let text = match &self.card {
                        Ok(name) if armed => format!("Стереть {name}? Повторите"),
                        _ => "Создать SD-карту".into(),
                    };
                    let b = egui::Button::new(RichText::new(text).strong().color(Color32::WHITE))
                        .fill(if armed { RED.gamma_multiply(0.6) } else { BLUE }).min_size(egui::vec2(180.0, 34.0));
                    if ui.add_enabled(known, b).clicked() {
                        // looked at on both clicks: another card since the first one asks again
                        let now = crate::sdcard::card_name();
                        if armed && now.is_ok() && now == self.card {
                            self.start("radxa-make", ctx);
                        } else {
                            self.confirm = now.is_ok().then_some("radxa-make");
                            self.card = now;
                        }
                    }
                    if ui.add_enabled(known, egui::Button::new("Добавить Wi-Fi").min_size(egui::vec2(140.0, 28.0)))
                        .on_hover_text("Для карты с системой Radxa до первого запуска. Данные сохранятся.").clicked() {
                        self.start("radxa-sd", ctx);
                    }
                    let armed = self.confirm == Some("stick-normal");
                    let text = match &self.card {
                        Ok(name) if armed => format!("Стереть {name}? Повторите"),
                        _ => "Восстановить носитель".into(),
                    };
                    let mut b = egui::Button::new(text).min_size(egui::vec2(150.0, 28.0));
                    if armed {
                        b = b.fill(RED.gamma_multiply(0.6));
                    }
                    if ui.add(b).on_hover_text("Если Windows не видит USB-накопитель или SD-карту либо предлагает форматирование, восстановите носитель. Все данные будут стёрты.").clicked() {
                        // looked at on both clicks here too
                        let now = crate::sdcard::stick_name();
                        if armed && now.is_ok() && now == self.card {
                            self.start("stick-normal", ctx);
                        } else {
                            self.confirm = now.is_ok().then_some("stick-normal");
                            self.card = now;
                        }
                    }
                });
                if let Err(e) = &self.card {
                    ui.colored_label(AMBER, display_ru(e));
                }
                step(ui, "3", "Вставьте карту в Radxa. Соедините USB-C с маркировкой OTG с ноутбуком или зарядным устройством телефона. Через 3 минуты нажмите «Настроить Radxa».");
                ui.horizontal(|ui| {
                    ui.label("Ключ SSH Radxa (необязательно)");
                    field(ui, &mut self.radxa_key, "SHA256:... проверка до входа", 240.0);
                });
                let b = egui::Button::new(RichText::new("Настроить Radxa").size(17.0).strong().color(Color32::WHITE)).fill(BLUE).min_size(egui::vec2(ui.available_width(), 42.0));
                if ui.horizontal(|ui| ui.add(b)).inner.clicked() {
                    self.start("radxa-setup", ctx);
                }
                step(ui, "4", "Через 2 минуты нажмите «Проверить Radxa». Если всё в порядке, подключите Radxa вместо iPhone, включите зажигание и подождите минуту. На iPhone один раз выберите «Настройки» → Bluetooth → BMW-CarPlay → «Создать пару».");
                if ui.horizontal(|ui| ui.add(egui::Button::new("Проверить Radxa").min_size(egui::vec2(180.0, 34.0)))).inner.clicked() {
                    self.start("radxa-check", ctx);
                }
                ui.label(RichText::new("После настройки подключите OTG Radxa к USB ноутбука для проверки. Отключите зарядное устройство.").small());
            });
        });
    }

    fn ssh_ui(&mut self, ui: &mut egui::Ui, running: bool, car: &Option<(String, u16)>, ctx: &egui::Context) {
        if let Some(a) = self.unlock_then {
            egui::Frame::group(ui.style()).fill(BLUE.gamma_multiply(0.25)).inner_margin(10.0).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.add(egui::Label::new(RichText::new(format!("Установка {}. SSH на этом NBT закрыт. Выполните шаги 2 и 3. После ответа ГУ программа включит постоянный SSH и продолжит установку. Не извлекайте флешку.", a.name)).strong()).wrap());
                if ui.small_button("Отмена").clicked() {
                    self.unlock_then = None;
                }
            });
        }
        ui.add(egui::Label::new("Открытие SSH для оригинального NBT (iDrive 4). Файл NBT-SSH из HU Tool встроен с разрешения автора. Бесплатно, на свой риск, только на стоянке.").wrap());
        let step = |ui: &mut egui::Ui, n: &str, text: &str| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(n).strong().color(BLUE).size(16.0));
                ui.label(text);
            });
        };
        ui.add_enabled_ui(!running, |ui| {
            egui::Frame::group(ui.style()).inner_margin(10.0).show(ui, |ui| {
                ui.set_width(ui.available_width());
                step(ui, "1", "Файл разблокировки встроен. Чтобы использовать свой, перетащите его сюда.");
                field(ui, &mut self.unlock_file, "встроенный (HU Tool NBT-SSH)", ui.available_width());
                step(ui, "2", "Оставьте в ноутбуке только одну флешку. При подготовке все данные будут стёрты, флешка будет отформатирована в FAT32 и на неё запишется файл.");
                let armed = self.confirm == Some("ssh-stick");
                let mut b = egui::Button::new(if armed { self.erases() } else { "Подготовить USB".into() }).min_size(egui::vec2(220.0, 34.0));
                if armed {
                    b = b.fill(RED.gamma_multiply(0.35));
                }
                if ui.horizontal(|ui| ui.add(b)).inner.clicked() {
                    self.erase_click("ssh-stick", ctx);
                }
                step(ui, "3", "Включите зажигание, подключите ENET и вставьте флешку в USB подлокотника. В iDrive откройте «Настройки» → «Обновление ПО» → «Обновить ПО». Сообщение о недоступности операции или другая ошибка ожидаемы. Оставьте флешку на 10 минут при включённом зажигании. Не извлекая её, нажмите «Перезагрузить ГУ» или удерживайте регулятор громкости около 30 секунд. Подождите 2 минуты. Если через 5 минут под шагом 4 нет сообщения о готовности, повторите шаг 3. Если не помогло, оставьте зажигание включённым на 30 минут без перезагрузки. Некоторые версии ПО NBT не поддерживают флешку.");
                self.button(ui, "reboot", "Перезагрузить ГУ", true, ctx);
                step(ui, "4", "Дождитесь сообщения о готовности под кнопкой (порт 31). Затем включите постоянный SSH, чтобы обходиться без флешки.");
                let on31 = car.as_ref().is_some_and(|(_, p)| *p == 31);
                let b = egui::Button::new(RichText::new("Постоянный SSH").size(17.0).strong().color(Color32::WHITE)).fill(BLUE).min_size(egui::vec2(ui.available_width(), 42.0));
                if ui.horizontal(|ui| ui.add_enabled(on31 || crate::test_hook("NBT_TEST_STICK_SSH").is_some(), b)).inner.clicked() {
                    self.start("ssh-open", ctx);
                }
                ui.label(RichText::new(match car {
                    Some((_, 31)) => "ГУ найдено на порту 31 (SSH с флешки). Готово.",
                    Some((_, 22)) => "SSH уже доступен постоянно на порту 22. Выберите NBT и нажмите «Установить».",
                    _ => "Ожидание ГУ на порту 31 (шаги 3 и 4).",
                }).small());
                step(ui, "5", "Установите CarPlay на странице NBT. Флешку можно оставить. Затем извлеките её, закройте автомобиль и дождитесь спящего режима. SSH будет доступен без флешки на порту 22. При сбоях My BMW или дистанционной блокировки откройте NBT → «Исправления» → «Онлайн-сервисы BMW» → «Исправить».");
            });
        });
    }

    /// CIC (iDrive 3): Apple CarPlay (bmw-cic-mmi) or Android Auto (josemalm32's AAPlugin), installed by the CIC itself
    /// from a USB stick. Laid out so a user gets through it alone: the three checks first, then the stick, the car,
    /// and the answers to the usual problems (Read CIC result turns the CIC's own report into one line).
    fn cic_ui(&mut self, ui: &mut egui::Ui, running: bool, below: f32, ctx: &egui::Context) {
        let before = (self.cic_carplay, self.cic_update, self.cic_new);
        ui.add_enabled_ui(!running, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.selectable_value(&mut self.cic_carplay, true, RichText::new("Apple CarPlay").size(15.0));
                ui.selectable_value(&mut self.cic_carplay, false, RichText::new("Android Auto").size(15.0));
                ui.label(RichText::new("Бесплатно. На свой риск. Только на стоянке.").weak().size(12.0));
            });
        });
        let cp = self.cic_carplay;
        if cp {
            ui.horizontal_wrapped(|ui| {
                ui.selectable_value(&mut self.cic_update, false, "Первая установка");
                ui.selectable_value(&mut self.cic_update, true, "Обновить CarPlay на этом CIC");
            });
        } else {
            ui.add_enabled_ui(!running, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.selectable_value(&mut self.cic_new, false, format!("Версия {}", crate::cic::VERSION));
                    ui.selectable_value(&mut self.cic_new, true, format!("Последняя версия — {}", crate::cic::NEW_VERSION));
                    if self.cic_new {
                        ui.label(RichText::new("Больше версий CIC, 720p. Возможны зависания изображения, отсутствие меню, звука или реакции на контроллер iDrive.").color(AMBER).size(12.0));
                    }
                });
            });
        }
        let up = cp && self.cic_update;
        let new = self.cic_new;
        if before != (self.cic_carplay, self.cic_update, self.cic_new) {
            self.confirm = None; // the first click was for something else
        }
        let step = |ui: &mut egui::Ui, n: &str, text: &str| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(n).strong().color(BLUE).size(16.0));
                ui.label(text);
            });
        };
        // a check the user does before anything: bold what, then why
        let need = |ui: &mut egui::Ui, what: &str, why: &str| {
            ui.horizontal_wrapped(|ui| {
                // an empty circle: still to check (a green tick read as already done)
                let (r, _) = ui.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::hover());
                ui.painter().circle_stroke(r.center(), 6.5, egui::Stroke::new(1.6, BLUE));
                ui.label(RichText::new(what).strong());
                ui.label(why);
            });
        };
        let max = (ui.available_height() - below).max(220.0); // the result and Details keep their place
        egui::ScrollArea::vertical().max_height(max).auto_shrink([false, true]).show(ui, |ui| {
            ui.add_enabled_ui(!running, |ui| {
                if !up {
                    egui::Frame::group(ui.style()).inner_margin(10.0).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new("Перед началом проверьте три пункта").strong().size(14.5));
                    need(ui, "CIC HIGH:", "широкий экран 8,8 дюйма с навигацией, не подходит CIC Business 6,5 дюйма.");
                    if cp {
                        need(ui, "Кодирование (один раз):", "CIC / HU_CIC — REMOTE_HMI = aktiv и SVS = aktiv (E-Sys или NCS Expert). Иначе меню CarPlay не появится.");
                        need(ui, "Ваши файлы MFi:", "certificate.p7b и identity.pk8. В комплект не входят, получить их за вас мы не можем. Без них iPhone не подключится.");
                    } else {
                        need(ui, "Кодирование (один раз):", if new { "CIC / HU_CIC — REMOTE_HMI = aktiv. Установщик сам проверит ПО CIC." }
                            else { "CIC / HU_CIC — REMOTE_HMI = aktiv. Только ПО CIC C1A или C16A." });
                        need(ui, "Ваш сертификат:", "Сертификат ГУ Android Auto, два файла PEM. В комплект не входят, получить их за вас мы не можем. Без них телефон не подключится.");
                    }
                    });
                }
                egui::Frame::group(ui.style()).inner_margin(10.0).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    if up {
                        step(ui, "1", "Файлы MFi и настройки сохранятся в автомобиле. Выбирать ничего не нужно.");
                    } else {
                    step(ui, "1", if cp { "Перетащите certificate.p7b и identity.pk8 сюда." } else { "Перетащите оба файла сертификата (PEM) сюда." });
                    ui.horizontal(|ui| {
                        let w = (ui.available_width() - 8.0) / 2.0;
                        field(ui, &mut self.cic_cert, if cp { "certificate.p7b" } else { "сертификат (PEM)" }, w);
                        field(ui, &mut self.cic_pkey, if cp { "identity.pk8" } else { "закрытый ключ (PEM)" }, w);
                    });
                    if cp {
                        ui.checkbox(&mut self.cic_rhd, "Правый руль");
                    }
                    }
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new("2").strong().color(BLUE).size(16.0));
                        let job = if up { "cic-update" } else { "cic-stick" };
                        let armed = self.confirm == Some(job);
                        let b = egui::Button::new(RichText::new(if armed { self.erases() } else if up { "Создать USB обновления".into() } else { "Подготовить USB для CIC".into() }).strong().color(Color32::WHITE))
                            .fill(if armed { RED.gamma_multiply(0.6) } else { BLUE }).min_size(egui::vec2(220.0, 32.0));
                        if ui.add(b).clicked() {
                            self.erase_click(job, ctx);
                        }
                        ui.label("оставьте одну флешку до 32 ГБ. Данные будут стёрты.");
                    });
                    step(ui, "3", if up { "Включите зажигание, подождите 2 минуты. Вставьте флешку в USB бардачка. Выберите контроллером iDrive пункт Update CarPlay и нажмите на контроллер. Не извлекайте флешку до автоматического перезапуска." } else if cp { "Включите зажигание, подождите 2 минуты. Вставьте флешку в USB бардачка. Выберите контроллером iDrive пункт Install CarPlay и нажмите на контроллер. Не извлекайте флешку до автоматического перезапуска." } else { "Включите зажигание и дождитесь запуска CIC. Вставьте флешку в USB автомобиля. Дождитесь автоматической установки и перезапуска, затем извлеките флешку." });
                    step(ui, "4", if up { "Извлеките флешку и подключите iPhone как раньше." } else if cp { "Извлеките флешку. Выберите CD/Мультимедиа → CarPlay → Connect, подключите iPhone к USB бардачка и разрешите CarPlay. Первый запуск занимает 1–2 минуты." } else if new { "Извлеките флешку, подключите телефон кабелем передачи данных. Выберите «Мультимедиа» → Android Auto → Connect." } else { "Извлеките флешку, подключите телефон кабелем передачи данных. Выберите «Мультимедиа» → Android Auto → Conectar Android Auto." });
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new("5").strong().color(BLUE).size(16.0));
                        if ui.add(egui::Button::new("Результат CIC").min_size(egui::vec2(160.0, 28.0))).clicked() {
                            self.start("cic-result", ctx);
                        }
                        ui.label("Есть проблемы? Вставьте флешку в ноутбук для диагностики.");
                    });
                    if cp {
                        ui.hyperlink_to("Беспроводной режим CIC требует TP-Link Archer T2UB Nano (с Bluetooth)", ADAPTER_CIC);
                    }
                });
                egui::Frame::group(ui.style()).inner_margin(10.0).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    egui::CollapsingHeader::new("Частые вопросы").default_open(false).show(ui, |ui| {
                        let qa = |ui: &mut egui::Ui, q: &str, a: &str| {
                            ui.label(RichText::new(q).strong());
                            ui.add(egui::Label::new(RichText::new(a).weak()).wrap());
                            ui.add_space(4.0);
                        };
                        if cp {
                            qa(ui, "В меню указано CIC Unsupported", "Если доступен Install CarPlay, проверьте REMOTE_HMI = aktiv в CIC / HU_CIC. Если доступны только Extract FS0 и Close, версия ПО CIC пока неизвестна CarPlay. Изменений нет.");
                            qa(ui, "Как отключить автозапуск CarPlay", "Снова вставьте флешку и выберите Config → Auto-open: OFF.");
                            qa(ui, "При подключении флешки ничего не происходит", "Дождитесь полного запуска CIC (2 минуты) и вставьте флешку в USB бардачка. Подготовьте её заново или попробуйте другую (USB 2.0, до 32 ГБ).");
                            qa(ui, "Нет CarPlay в меню CD/Мультимедиа", "Проверьте REMOTE_HMI = aktiv в CIC / HU_CIC. Если уже включено, возможна известная ошибка CarPlay на ПО CIC B1003-500-0947B. Дождитесь обновления и снова вставьте флешку. Проверьте установку через «Результат CIC».");
                            qa(ui, "CarPlay есть в меню, но iPhone не подключается", "Проверьте файлы MFi через «Результат CIC», порт USB бардачка и кабель передачи данных. На iPhone разрешите CarPlay в «Настройки» → «Основные» → CarPlay. При первом запуске подождите 2 минуты.");
                            qa(ui, "Нет звука при звонках или в Siri", "Закодируйте SVS = aktiv в CIC / HU_CIC.");
                            qa(ui, "Беспроводной CarPlay", "Нужен USB-адаптер Wi-Fi и Bluetooth на RTL8821CU (TP-Link Archer T2UB Nano). T2U Nano без Bluetooth предназначен для NBT и здесь не работает. Сначала настройте проводной CarPlay.");
                            qa(ui, "\"This CIC's software is not supported\"", "Поддерживается большинство версий ПО CIC 2009–2012 годов. Это не поломка. Поддержка вашей версии может появиться в обновлении.");
                            qa(ui, "Как удалить CarPlay", "Кнопка «Удалить CarPlay» ниже создаёт флешку для удаления без меню. На установочной флешке выберите Uninstall CarPlay.");
                        } else {
                            qa(ui, "При подключении флешки ничего не происходит", "Дождитесь запуска CIC и вставьте флешку. Подготовьте её заново или попробуйте другую.");
                            qa(ui, "Нет Android Auto в меню «Мультимедиа»", "Проверьте REMOTE_HMI = aktiv, отключите разделение экрана CIC. Возможно, ПО CIC не поддерживается. Уточните через «Результат CIC».");
                            qa(ui, "Как удалить Android Auto или вернуть старую версию", "На странице проекта ниже выберите Releases → AAPlugin-Uninstaller. Распакуйте на пустую флешку FAT32 и вставьте её в автомобиль.");
                            qa(ui, "Телефон не подключается", "На флешке должен быть ваш сертификат ГУ. Используйте кабель передачи данных.");
                        }
                    });
                    ui.horizontal_wrapped(|ui| {
                        if cp {
                            let armed = self.confirm == Some("cic-remove");
                            let mut b = egui::Button::new(if armed { self.erases() } else { "Удалить CarPlay".into() }).min_size(egui::vec2(160.0, 28.0));
                            if armed {
                                b = b.fill(RED.gamma_multiply(0.35));
                            }
                            if ui.add(b).clicked() {
                                self.erase_click("cic-remove", ctx);
                            }
                        }
                        let project = if cp { crate::cic::CPL_PROJECT } else { crate::cic::PROJECT };
                        ui.label("Автор:");
                        link(ui, "страница проекта", project);
                    });
                });
            });
        });
    }

    /// the menu on the left: every head unit, then the tools, then the version
    fn menu_ui(&mut self, ui: &mut egui::Ui, unit: Option<Unit>) {
        ui.visuals_mut().selection.bg_fill = BLUE;
        ui.visuals_mut().selection.stroke.color = Color32::WHITE;
        ui.spacing_mut().item_spacing.y = 3.0;
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.label(bold("NBT CarPlay", 19.0));
            // the version big: a phone photo of this window shows at once which one the user has
            ui.label(bold(concat!("v", env!("CARGO_PKG_VERSION")), 15.0).color(LIGHT_BLUE));
        });
        link(ui, "от esysmax", ESYSMAX);
        let item = |ui: &mut egui::Ui, on: bool, text: &str| {
            ui.add(egui::Button::selectable(on, RichText::new(text).size(14.0)).min_size(egui::vec2(ui.available_width(), 32.0)))
        };
        ui.with_layout(egui::Layout::top_down_justified(egui::Align::LEFT), |ui| {
            ui.add_space(10.0);
            ui.label(RichText::new("АВТОМОБИЛЬ").size(12.0).weak());
            for g in Unit::ALL {
                let b = item(ui, self.tab == 0 && self.group == g, g.short()).on_hover_text(g.years());
                if unit == Some(g) {
                    ui.painter().circle_filled(egui::pos2(b.rect.right() - 14.0, b.rect.center().y), 5.0, GREEN); // the one on the cable
                }
                if b.clicked() {
                    self.show_unit(g);
                }
            }
            let mut tool = |ui: &mut egui::Ui, tab: u8, text: &str| {
                if item(ui, self.tab == tab, text).clicked() {
                    self.tab = tab;
                    self.confirm = None;
                    self.card = Ok(String::new());
                }
            };
            tool(ui, 4, "CIC");
            ui.add_space(12.0);
            ui.label(RichText::new("ИНСТРУМЕНТЫ").size(12.0).weak());
            tool(ui, 3, "NBT — открыть SSH");
            tool(ui, 1, "NBT без кабеля (Radxa)");
            tool(ui, 5, "Удалённая установка");
            ui.add_space(12.0);
            tool(ui, 2, "О программе");
        });
        ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
            ui.add_space(8.0);
            link(ui, "esysmax.com", ESYSMAX);
            update_ui(ui, &self.update);
        });
    }

    /// a head unit's own page, with its default password
    fn show_unit(&mut self, g: Unit) {
        self.tab = 0;
        self.confirm = None;
        if g != self.group {
            self.group = g;
            if let Some(p) = default_for(g, &self.password) {
                self.password = p.into();
            }
        }
    }

    /// Install for someone: the car is somewhere else, reached through car-link.exe and a VPN
    fn remote_ui(&mut self, ui: &mut egui::Ui, running: bool) {
        for t in [
            "1. Клиент подключает ноутбук к автомобилю по ENET и включает VPN. Подключите свой ПК к той же VPN.",
            "2. Клиент запускает car-link.exe (отправьте только этот файл из папки программы) и сообщает вам код и адрес VPN.",
            "3. Введите данные ниже. Когда строка станет зелёной, выберите ГУ клиента в меню, нажмите «Проверить», затем «Установить».",
        ] {
            ui.label(t);
        }
        egui::Grid::new("remote").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
            ui.label("Адрес клиента");
            ui.add_enabled_ui(!running, |ui| field(ui, &mut self.remote_addr, "Адрес VPN, например 100.101.102.103", 260.0));
            ui.end_row();
            ui.label("Код подключения");
            ui.add_enabled_ui(!running, |ui| field(ui, &mut self.remote_code, "6 цифр", 120.0));
            ui.end_row();
            ui.label("Ключ SSH головного устройства");
            ui.add_enabled_ui(!running, |ui| field(ui, &mut self.host_key, "Необязательно, SHA256:... из прошлой проверки", 260.0));
            ui.end_row();
        });
        ui.label("При прямом подключении кабелем оставьте адрес и код пустыми.");
        ui.label(RichText::new("Если указать ключ из прошлой операции, программа войдёт только на это ГУ. Ключ отображается в разделе «Подробности».").weak().size(12.5));
        ui.label(RichText::new("Можно использовать программу удалённого рабочего стола клиента. Клиент сообщает код, вы подключаетесь.").weak().size(12.5));
    }

    /// the Apps list of the head unit picked in the menu
    fn apps_ui(&mut self, ui: &mut egui::Ui, connected: bool, log: &str, ctx: &egui::Context) {
        let g = self.group;
        if APPS.iter().any(|a| a.unit == g && a.early()) {
            ui.label(RichText::new(EARLY).size(12.5).color(ORANGE)); // once for the whole list
        }
        let total = crate::ALL_PACKAGES.len();
        let packages = self.s.lock().unwrap().packages; // None: still looking (a few seconds): no line yet
        match packages {
            Some(n) if n == total => {
                ui.label(RichText::new("Готово к работе без интернета. HUD Plus, кнопки «Открыть» и флешка CIC требуют загрузки при первом запуске. Сделайте это дома.").small().color(GREEN));
            }
            // run from inside the zip: Windows unpacks only the exe to a temp folder, the packages are not next to it
            _ if self.exe_dir.to_string_lossy().to_lowercase().contains("\\appdata\\local\\temp\\") => {
                ui.label(RichText::new("Программа запущена из ZIP. Закройте её, нажмите правой кнопкой на архив, выберите «Извлечь всё» и запустите «NBT-CarPlay-RU.exe» из распакованной папки.").small().color(ORANGE));
            }
            Some(n) => {
                ui.label(RichText::new(format!("На ноутбуке {n} из {total} пакетов. Перед поездкой запустите программу с интернетом (Wi-Fi). Остальные пакеты загрузятся автоматически.")).small().color(ORANGE));
            }
            None => {}
        }
        egui::Frame::group(ui.style()).inner_margin(6.0).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 2.0;
            let rows: Vec<&'static AppEntry> = APPS.iter().filter(|a| a.unit == g && !a.is_fix()).collect();
            // one blue button: the usual next click (SSH open already: the first app itself)
            let first = rows.iter().position(|a| connected && a.btn == Btn::App).unwrap_or(0);
            for (i, a) in rows.iter().enumerate() {
                if i > 0 {
                    ui.separator();
                }
                self.app_row(ui, a, i == first, ctx);
            }
        });
        let fixes: Vec<&'static AppEntry> = APPS.iter().filter(|a| a.unit == g && a.is_fix()).collect();
        if !fixes.is_empty() {
            // a Check that names the fix opens the list
            let open = (log.contains("click Fix iDrive controller") || crate::test_hook("NBT_GUI_FIXES").is_some()).then_some(true);
            egui::CollapsingHeader::new("Исправления при неполадках").open(open).show(ui, |ui| {
                if g == Unit::Nbt {
                    ui.label(bold("iPhone постоянно подключается и отключается (кабель)", 14.5));
                    ui.label("1. Обновите iPhone: на iOS 27.2.1 связь обрывалась и у других владельцев, у одного из них помогла iOS 27.3. 2. Очень короткий кабель с передачей данных (около 20 см) прямо в USB-порт подлокотника, без хаба. 3. На экране автомобиля удерживайте BACK, нажмите OPTION, затем Settings, Connections, Wired: отметьте Limit supplied power for connected device и подключите iPhone снова. Не помогло? Сразу после попытки нажмите «Проверить», затем «Сохранить логи».");
                    ui.separator();
                    ui.label(bold("Нет звука в CarPlay или Android Auto", 14.5));
                    ui.label("На экране автомобиля удерживайте BACK, нажмите OPTION, затем Settings, Sound, Playback method: выберите Legacy (F6) и нажмите «Перезагрузить ГУ». На некоторых старых версиях ПО NBT это не помогает.");
                    ui.separator();
                }
                for a in fixes {
                    self.app_row(ui, a, false, ctx);
                    ui.separator();
                }
            });
        }
    }

    /// one app: name and buttons, what it does in one line, and what it does in the car on a click
    fn app_row(&mut self, ui: &mut egui::Ui, a: &'static AppEntry, main: bool, ctx: &egui::Context) {
        ui.horizontal(|ui| {
            ui.label(bold(a.name, 14.5));
            // who made it, next to the name (a click opens the project); cut short, or left out, so the buttons always fit
            let width = ui.available_width() - if matches!(a.btn, Btn::InStore | Btn::BuiltIn) { 130.0 } else { 255.0 };
            if !a.url.is_empty() && width > 50.0 {
                ui.scope(|ui| {
                    ui.set_max_width(width);
                    let by = egui::Label::new(RichText::new(format!("от {}", a.author())).size(12.0).weak()).truncate().sense(egui::Sense::click());
                    if ui.add(by).on_hover_text(a.url).clicked() {
                        ui.ctx().open_url(egui::OpenUrl::new_tab(a.url));
                    }
                });
            }
            if a.new {
                ui.label(RichText::new("новое").small().color(AMBER));
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| match a.btn {
                Btn::InStore => {
                    ui.label(RichText::new("в магазине").weak().size(12.0));
                }
                Btn::BuiltIn => {
                    ui.label(RichText::new("встроено").weak().size(12.0));
                }
                Btn::Open(action, label) => {
                    // its author's installer, on this laptop: it connects, installs and removes by itself
                    if ui.add(Self::go(label, 186.0, main)).clicked() {
                        self.start(action, ctx);
                    }
                }
                Btn::Pair((first, first_label), (second, second_label)) => {
                    self.armed(ui, a.id, second_label, second, ctx);
                    let sure = first.starts_with("knob") || first.starts_with("online"); // a fix restarts the head unit: asked twice
                    if sure {
                        let key = first;
                        let armed = self.confirm == Some(key);
                        let mut b = Self::go(if armed { "Точно?" } else { first_label }, 96.0, main);
                        if armed {
                            b = b.fill(RED.gamma_multiply(0.6));
                        }
                        if ui.add(b).clicked() {
                            if armed { self.start(first, ctx) } else { self.confirm = Some(key) }
                        }
                    } else if ui.add(Self::go(first_label, 96.0, main)).clicked() {
                        self.start(first, ctx);
                    }
                }
                Btn::App => {
                    if self.armed(ui, a.id, "Удалить", "uninstall", ctx) {
                        self.pick(a);
                        self.start("uninstall", ctx);
                    }
                    if ui.add(Self::go("Установить", 96.0, main)).clicked() {
                        let no_ssh = { let g = self.s.lock().unwrap(); g.car.is_none() && g.searched && g.cable } && remote_target(&self.remote_addr, &self.remote_code).is_none();
                        if a.unit == Unit::Nbt && no_ssh {
                            // SSH closed (a stock NBT): the stick steps first, then the app goes on by itself
                            self.unlock_then = Some(a);
                            {
                                let mut g = self.s.lock().unwrap();
                                g.action = ""; // only the Make SSH permanent of this flow leads on
                                g.code = None; // no old result box on the NBT Open SSH page
                                g.log.clear();
                            }
                            self.tab = 3;
                        } else {
                            self.pick(a);
                            self.start("install", ctx);
                        }
                    }
                }
            });
        });
        ui.add(egui::Label::new(RichText::new(a.what).weak().size(12.5)).wrap());
        if let Some((label, url)) = a.buy {
            ui.hyperlink_to(RichText::new(label).size(12.0), url);
        }
        if let Some(url) = a.page {
            ui.hyperlink_to(RichText::new("Страница проекта").size(12.0), url);
        }
        egui::CollapsingHeader::new(RichText::new("В автомобиле").size(12.0)).id_salt(a.id).default_open(crate::test_hook("NBT_GUI_INCAR").as_deref() == Some(a.id)).show(ui, |ui| {
            ui.add(egui::Label::new(RichText::new(a.car).size(12.5)).wrap());
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Автор").size(12.0).weak());
                if a.url.is_empty() {
                    ui.label(RichText::new(a.by).size(12.0));
                } else {
                    ui.hyperlink_to(RichText::new(a.by).size(12.0), a.url);
                }
            });
        });
    }

    /// a Remove / Undo button: asks once more before its job; true when the job should start now (Btn::App picks it)
    fn armed(&mut self, ui: &mut egui::Ui, key: &'static str, label: &str, action: &'static str, ctx: &egui::Context) -> bool {
        let armed = self.confirm == Some(key);
        let mut b = egui::Button::new(if armed { "Точно?" } else { label }).min_size(egui::vec2(84.0, 26.0));
        if armed {
            b = b.fill(RED.gamma_multiply(0.35));
        }
        if !ui.add(b).clicked() {
            return false;
        }
        if !armed {
            self.confirm = Some(key);
            return false;
        }
        if action == "uninstall" {
            return true;
        }
        self.start(action, ctx);
        false
    }

    /// a row's own button; blue on one row only
    fn go(label: &str, width: f32, main: bool) -> egui::Button<'static> {
        let b = egui::Button::new(RichText::new(label).strong().color(Color32::WHITE)).min_size(egui::vec2(width, 28.0));
        if main { b.fill(BLUE) } else { b }
    }

    /// what the next install / uninstall is: the app's own choices, and its head unit kind only
    fn pick(&mut self, a: &AppEntry) {
        self.en_carplay = a.carplay;
        self.evo_aa = a.android_auto;
        self.app_for = Some(a.unit);
        self.app_id = a.app;
    }

    fn button(&mut self, ui: &mut egui::Ui, action: &'static str, label: &str, confirm: bool, ctx: &egui::Context) {
        let armed = self.confirm == Some(action);
        let text = if armed { format!("Подтвердите нажатием") } else { label.to_string() };
        let mut b = egui::Button::new(text).min_size(egui::vec2(132.0, 34.0));
        if armed {
            b = b.fill(RED.gamma_multiply(0.35));
        }
        if ui.add(b).clicked() {
            if confirm && !armed {
                self.confirm = Some(action);
            } else {
                self.start(action, ctx);
            }
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let remote = remote_target(&self.remote_addr, &self.remote_code);
        let incomplete_link = self.link_requested() && remote.is_none();
        let (running, code, log, action, car, searched, bad_code, cable, unit, adapter) = {
            let mut g = self.s.lock().unwrap();
            if g.remote != remote || g.incomplete_link != incomplete_link {
                // another target: forget what the last search found
                g.remote = remote.clone();
                g.incomplete_link = incomplete_link;
                self.confirm = None;
                g.car = None;
                g.searched = false;
                g.bad_code = false;
                g.cable = false;
                g.adapter = None;
            }
            // the kind the last job saw, only while that same head unit is connected (another car, unplugged: not known)
            let unit = if g.car.is_some() && g.car == g.job_car { unit_kind(&g.log) } else { None };
            (g.running, g.code, g.log.clone(), g.action, g.car.clone(), g.searched, g.bad_code, g.cable, unit, g.adapter)
        };
        // never close in the middle of a job: the head unit would be left half written
        if ctx.input(|i| i.viewport().close_requested()) && running {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.close_warned = true;
        }
        if !running {
            self.close_warned = false;
        }
        if let Some((path, _, start)) = self.shot.clone() {
            // the README pictures: dark; NBT_GUI_SHOT_AT = idle (after the first search), progress (mid-install) or
            // done (the job's result shown); then the program ends (a job still running is left to the test)
            ctx.set_theme(egui::Theme::Dark);
            ctx.request_repaint();
            let at = crate::test_hook("NBT_GUI_SHOT_AT").unwrap_or_default();
            let now = match at.as_str() {
                "progress" => running && progress(&log).is_some_and(|p| (0.3..0.8).contains(&p)),
                "done" => !running && code.is_some(),
                _ => searched && start.elapsed() > Duration::from_secs(2),
            };
            if !self.shot_sent && (now || start.elapsed() > Duration::from_secs(90)) {
                self.shot_sent = true;
                ctx.request_screenshot(move |img| {
                    let _ = save_bmp(&path, &img);
                    std::process::exit(0);
                });
            }
        }
        if let Some(a) = self.auto {
            let ready = if a.starts_with("radxa") || a == "logs" { searched } else { car.is_some() }; // logs: a report even with no head unit
            if ready && code.is_none() && !running {
                self.start(a, &ctx);
            } else if code.is_some() && !running {
                self.auto = None;
                let c = ctx.clone();
                std::thread::spawn(move || {
                    std::thread::sleep(Duration::from_secs(4));
                    c.send_viewport_cmd(egui::ViewportCommand::Close);
                    c.request_repaint();
                });
            }
        }
        if let Some(a) = self.unlock_then {
            let (last, done) = { let g = self.s.lock().unwrap(); (g.action, g.code.is_some()) };
            match unlock_step(car.as_ref().map(|c| c.1), running, last, done) {
                Some("install") => {
                    self.unlock_then = None;
                    self.tab = 0;
                    self.pick(a);
                    self.start("install", &ctx);
                }
                Some(s) => self.start(s, &ctx),
                None => {}
            }
        }
        let dropped: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).collect());
        if self.tab == 4 {
            // the CIC page: both files may come at once; a certificate or its key, told apart by what the file says
            for p in &dropped {
                let head = std::fs::read(p).map(|d| String::from_utf8_lossy(&d[..d.len().min(4096)]).into_owned()).unwrap_or_default();
                let pk8 = p.extension().is_some_and(|e| e.eq_ignore_ascii_case("pk8"));
                if pk8 || head.contains("PRIVATE KEY") { self.cic_pkey = p.display().to_string() } else { self.cic_cert = p.display().to_string() }
            }
        } else if let Some(p) = dropped.first().filter(|_| self.tab == 3) {
            self.unlock_file = p.display().to_string();
        }
        let mut side = egui::Frame::side_top_panel(ui.style());
        side.fill = Color32::from_gray(21);
        egui::Panel::left("menu").exact_size(212.0).resizable(false).frame(side).show(ui, |ui| self.menu_ui(ui, unit));
        egui::CentralPanel::default().show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 8.0;
            ui.add_space(4.0);
            // a Check that found the head unit opens its page once; the user can still look at any other
            if self.tab == 0 && unit.is_some() && unit != self.seen_unit {
                self.seen_unit = unit;
                self.show_unit(unit.unwrap_or(Unit::Nbt));
            }
            let g = self.group;
            let (title, about_it) = match self.tab {
                1 => ("NBT без кабеля (Radxa)", "Только для оригинального NBT с iDrive 4"),
                2 => ("О программе", ""),
                3 => ("NBT — открыть SSH", "Только для оригинального NBT с iDrive 4"),
                4 => ("CIC", "iDrive 3, 2009–2013"),
                5 => ("Удалённая установка", "Удалённое подключение"),
                _ => (g.short(), g.years()),
            };
            ui.horizontal(|ui| {
                ui.label(bold(title, 22.0));
                ui.label(RichText::new(about_it).weak().size(14.0));
            });
            // what stays free under a page for the job's result and its details
            let below = if running || code.is_some() { 230.0 } else { 0.0 };
            if self.tab == 2 {
                about(ui, &self.update);
                return;
            }
            // car status
            let status = |ui: &mut egui::Ui| {
                ui.horizontal(|ui| match (&car, searched, running) {
                    _ if incomplete_link => {
                        ui.label("Введите адрес и шестизначный код или очистите оба поля для подключения кабелем.");
                    }
                    (Some((h, p)), _, _) => {
                        dot(ui, GREEN);
                        ui.label(RichText::new(format!("ГУ подключено{}  ({h}, порт {p})", unit.map(|u| format!(": {}", u.name())).unwrap_or_default())).strong());
                    }
                    (None, _, true) => {
                        ui.spinner();
                        ui.label("Работа с головным устройством…");
                    }
                    (None, false, _) => {
                        ui.spinner();
                        ui.label("Поиск головного устройства…");
                    }
                    (None, true, _) if bad_code => {
                        dot(ui, RED);
                        ui.label("Код отклонён. Введите текущие 6 цифр из окна клиента.");
                    }
                    (None, true, _) if remote.is_some() => {
                        dot(ui, Color32::GRAY);
                        ui.label("Нет ответа. Проверьте окно car-link, VPN с обеих сторон, кабель ENET и зажигание.");
                    }
                    (None, true, _) if cable && adapter.is_some() => {
                        dot(ui, Color32::from_rgb(230, 170, 60));
                        ui.add(egui::Label::new(format!("Автомобиль отвечает через Wi-Fi ENET или роутер (ноутбук получил адрес {}). Поиск продолжается, но для SSH обычно нужен прямой кабель ENET от сетевого порта ноутбука к OBD.", adapter.map(|a| a.to_string()).unwrap_or_default())).wrap());
                    }
                    (None, true, _) if cable => {
                        dot(ui, Color32::from_rgb(230, 170, 60));
                        ui.add(egui::Label::new("Автомобиль отвечает по ENET, но SSH на портах 22 и 31 закрыт. Для NBT нажмите «Установить» (понадобится флешка, см. «NBT — открыть SSH») или используйте FeatureInstaller (FC). Для NBT EVO и EntryNav2 нужна отдельная разблокировка SSH. После перезапуска адрес ГУ может временно измениться. Поиск продолжается.").wrap());
                    }
                    (None, true, _) => {
                        dot(ui, Color32::GRAY);
                        ui.label("ГУ не найдено. Подключите ENET, включите зажигание и дождитесь запуска iDrive.");
                    }
                });
            };
            let page = |ui: &mut egui::Ui, add: &mut dyn FnMut(&mut egui::Ui)| {
                let max = (ui.available_height() - below).max(200.0);
                egui::ScrollArea::vertical().id_salt("page").max_height(max).auto_shrink([false, true]).show(ui, |ui| add(ui));
            };
            match self.tab {
                1 => page(ui, &mut |ui| self.radxa_ui(ui, running, &ctx)),
                3 => page(ui, &mut |ui| self.ssh_ui(ui, running, &car, &ctx)),
                4 => self.cic_ui(ui, running, below, &ctx),
                5 => {
                    egui::Frame::group(ui.style()).inner_margin(10.0).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        status(ui);
                    });
                    page(ui, &mut |ui| self.remote_ui(ui, running));
                }
                _ => {
                    ui.add(egui::Label::new(RichText::new(g.note()).weak()).wrap());
                    // iDrive 7 / 8: its installers open in windows of their own and find the car themselves
                    let ours = g != Unit::Mgu;
                    if ours {
                        egui::Frame::group(ui.style()).inner_margin(10.0).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            status(ui);
                            // user root, always: only its password is asked
                            ui.horizontal(|ui| {
                                ui.label("Пароль root").on_hover_text("Пользователь root. Используйте пароль, полученный при разблокировке SSH.");
                                ui.add_enabled_ui(!running, |ui| secret(ui, &mut self.password, "пароль от SSH", 200.0, &mut self.show_password));
                                ui.add_enabled(!running, egui::Checkbox::new(&mut self.remember, "Запомнить"));
                            });
                        });
                        if !running && code.is_none() {
                            let next = if car.is_some() {
                                "Нажмите «Проверить» для чтения данных ГУ и дальнейших инструкций."
                            } else {
                                "Не знаете тип ГУ? Подключите кабель и нажмите «Проверить». Программа определит ГУ и откроет его страницу."
                            };
                            egui::Frame::group(ui.style()).stroke(egui::Stroke::new(1.0, AMBER)).inner_margin(10.0).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.colored_label(AMBER, next);
                            });
                        }
                    }
                    let target_ready = !self.link_requested() || remote.is_some();
                    ui.add_enabled_ui(!running && target_ready, |ui| {
                        // every add-on on its own row: Install / Remove; a click works with no head unit found too (the job says why)
                        // its own scroll: the buttons, the result and Details below always stay in view
                        let max = (ui.available_height() - below - if ours { 46.0 } else { 0.0 }).max(130.0);
                        egui::ScrollArea::vertical().id_salt(("apps", g.arg())).max_height(max).auto_shrink([false, true]).show(ui, |ui| {
                            self.apps_ui(ui, car.is_some(), &log, &ctx);
                            egui::CollapsingHeader::new("Перед началом").id_salt(("before", g.arg())).show(ui, |ui| {
                                for t in g.before() {
                                    ui.label(*t);
                                }
                                ui.label(RichText::new("Во время работы сон и блокировка ноутбука отключены. История сохраняется в nbt-aa-history.txt.").weak());
                                if ui.button("Открыть историю").clicked() {
                                    let _ = crate::system_cmd(r"System32\notepad.exe").arg(self.exe_dir.join("nbt-aa-history.txt")).spawn();
                                }
                            });
                        });
                        if ours {
                            ui.horizontal_wrapped(|ui| {
                                self.button(ui, "check", "Проверить", false, &ctx);
                                self.button(ui, "reboot", "Перезагрузить ГУ", true, &ctx);
                                self.button(ui, "logs", "Сохранить логи", false, &ctx);
                            });
                        }
                    });
                }
            }
            // result
            if running {
                if matches!(action, "install" | "radxa-make") {
                    if let Some(p) = progress(&log) {
                        ui.add(egui::ProgressBar::new(p).show_percentage());
                    }
                }
                let last = log.lines().rev().map(str::trim).find(|l| !l.is_empty()).unwrap_or("Запуск…");
                let file = |l: &str| l.split_whitespace().next().unwrap_or("").to_string();
                let now = match last.split_once(' ') {
                    Some(("write", rest)) => format!("Копирование {}", file(rest)),
                    Some(("same", rest)) => format!("Уже есть — {}", file(rest)),
                    Some(("copy", rest)) => format!("Копирование {}", file(rest)),
                    Some(("card", rest)) => format!("SD-карта — {}", rest.to_lowercase()),
                    _ => last.to_string(),
                };
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(if last.starts_with("card ") { display_ru(last.trim()) } else { display_ru(&now) });
                    if action == "radxa-make" && ui.button("Стоп").on_hover_text("Запись карты останется незавершённой.").clicked() {
                        self.s.lock().unwrap().stop = true;
                    }
                });
                if self.close_warned {
                    ui.colored_label(RED, if action == "radxa-make" { "Идёт запись карты. Дождитесь окончания или нажмите «Стоп»." } else { "Дождитесь завершения операции перед закрытием." });
                }
            } else if let Some(c) = code {
                let (color, text) = if c == 0 {
                    let t = match action {
                        "install" => "Готово. ГУ перезагружается. Не выключайте зажигание 2 минуты.",
                        "uninstall" if log.contains("nothing to remove") => "Приложение не установлено. Удалять нечего.",
                        "uninstall" if log.contains("NBT Evo ID4 removed") => "Удалено. Выключите зажигание, дождитесь, пока экран погаснет, и включите снова.",
                        "uninstall" => "Удалено. ГУ перезагружается.",
                        "reboot" => "ГУ перезагружается.",
                        "logs" => "Журналы сохранены. Имя файла указано ниже.",
                        "radxa-make" | "radxa-sd" => "SD-карта готова. Вставьте её в Radxa и включите питание. Через 3 минуты нажмите «Настроить Radxa».",
                        "radxa-setup" => "Radxa настроена и перезапустится в режиме автомобильного Wi-Fi. Затем подключите её к NBT и один раз отметьте: BACK, OPTION, Settings > Connections > Wired.",
                        "radxa-check" => "Проверка Radxa завершена. Подробности ниже.",
                        "stick-normal" => "Флешка восстановлена и пуста.",
                        "off-stick" => "Аварийная флешка готова. В автомобиле: отключите телефон, вставьте флешку, перезапустите ГУ.",
                        "ssh-stick" => "Флешка готова. Выполните шаги 3 и 4 в автомобиле.",
                        "cic-stick" => "Флешка CIC готова. Выполните шаг 3 в автомобиле.",
                        "cic-update" => "Флешка обновления готова. В автомобиле выполните шаг 3 — Update CarPlay.",
                        "id6-installer" => "В ID6 App Installer выберите приложения. Оставьте Strobe и MApps выключенными.",
                        "mynbt-apps" => "В myNBT Apps Manager нажмите Connect и выберите приложения. Не меняйте CarPlay, чтобы сохранить текущую версию.",
                        "bav-ssh" => "В Bavarian SSH Client оставьте Car IP пустым, нажмите Enable SSH, затем здесь «Проверить».",
                        "evo-ssh" => "ПО NBT EVO 007.xxx. Открыта утилита SSH. Подключите зарядное устройство к АКБ и следуйте инструкциям.",
                        "mgu-ssh" => "MGU-SSH запущен от администратора. Сохраните кодировку, затем запустите автоматическую процедуру.",
                        "mgu-first-install" => "Установщик mgu Store открылся в отдельном окне. Ответьте на его вопросы.",
                        "mgu-uninstall" => "Программа удаления mgu Store открыта в отдельном окне. Она запросит подтверждение.",
                        "cic-remove" => "Флешка удаления готова. Дождитесь запуска CIC, вставьте флешку в USB бардачка и дождитесь перезагрузки.",
                        "cic-result" => "Отчёт CIC приведён ниже.",
                        "knob-fix" if log.contains("fix added") => "Исправление esysmax применено. После перезагрузки ГУ проверьте контроллер iDrive в CarPlay.",
                        "knob-unfix" if log.contains("fix removed") => "Исправление контроллера отменено. ГУ перезагружается.",
                        "online-fix" if log.contains("online fix done") => "Исправление esysmax применено. После перезагрузки ГУ подождите несколько минут до восстановления My BMW и дистанционной блокировки.",
                        "online-undo" if log.contains("fix undone") => "Отменено. ГУ перезагружается.",
                        "online-fix" | "online-undo" | "knob-fix" | "knob-unfix" => UNCHANGED,
                        "ssh-open" => "SSH включён постоянно. Установите CarPlay. После перехода автомобиля в спящий режим SSH будет доступен на порту 22.",
                        _ => "Готово.",
                    };
                    // a check says its own verdict: "All good ..." or the first thing to do
                    let lines: Vec<&str> = log.lines().map(str::trim).collect();
                    let verdict = lines.iter().position(|l| l.starts_with("All good")).map(|i| lines[i].to_string()).or_else(|| {
                        lines.iter().position(|l| *l == "To do:").and_then(|i| lines.get(i + 1)).map(|l| format!("To do: {}", l.trim_start_matches("- ")))
                    });
                    // installed or removed, but the restart did not happen: say so, with what to do
                    let by_hand = log.lines().map(str::trim).find(|l| l.contains("it yourself:"));
                    // a fix that changed nothing says why in its last line
                    let why = log.lines().rev().map(str::trim).find(|l| !l.is_empty()).unwrap_or(t);
                    match (action, verdict) {
                        ("logs", Some(v)) => (if v.starts_with("To do") { AMBER } else { GREEN }, format!("Журналы сохранены. {}", display_ru(&v))),
                        ("online-fix" | "online-undo" | "knob-fix" | "knob-unfix", _) if t == UNCHANGED => (GREEN, why.to_string()),
                        ("install" | "uninstall", _) if by_hand.is_some() => {
                            (AMBER, format!("{} Автоперезагрузка не удалась. {}", if action == "install" { "Установлено." } else { "Удалено." }, display_ru(by_hand.unwrap_or(""))))
                        }
                        ("cic-result", _) if log.lines().any(|l| l.starts_with("TO DO: ")) => (AMBER,
                            log.lines().find_map(|l| l.strip_prefix("TO DO: ")).unwrap_or_default().to_string()),
                        ("cic-result", _) if log.lines().any(|l| l.starts_with("RESULT: ")) => (GREEN,
                            log.lines().find_map(|l| l.strip_prefix("RESULT: ")).unwrap_or_default().to_string()),
                        ("cic-stick", _) if log.contains("CarPlay will NOT connect") => (AMBER,
                            "Флешка готова, но без ваших файлов MFi подключение CarPlay невозможно (шаг 1).".to_string()),
                        ("cic-stick", _) if log.contains("will NOT connect") => (AMBER,
                            "Флешка готова, но без вашего сертификата подключение Android Auto невозможно (шаг 1).".to_string()),
                        ("install", _) if log.contains("already installed: nothing to do") => (GREEN, "Уже установлено. Действия не требуются.".to_string()),
                        ("check" | "radxa-check", Some(v)) if v.starts_with("To do") => (AMBER, v),
                        ("check" | "radxa-check", Some(v)) => (GREEN, v),
                        _ => (GREEN, t.to_string()),
                    }
                } else {
                    let e = log.lines().rev().find_map(|l| l.trim().strip_prefix("ERROR: ")).unwrap_or("Операция прервана до завершения.");
                    let code = log.lines().rev().find_map(|l| l.trim().strip_prefix("ERROR CODE: ")).map(|c| format!("{c}: ")).unwrap_or_default();
                    (RED, format!("{code}{e}"))
                };
                // under an error: what it means and what to do, in plain words
                let help = (c != 0).then(|| log.lines().rev().find_map(|l| l.trim().strip_prefix("WHAT TO DO: ")).unwrap_or(crate::STUCK));
                let localized = text.split_once(": ").and_then(|(code, _)| error_ru(code).map(|(title, hint)| (format!("{code}: {title}"), hint)));
                let (text, help) = match localized {
                    Some((title, hint)) if c != 0 => {
                        let detail = text.split_once(": ").map(|(_, e)| e).unwrap_or("");
                        let ru = display_ru(detail);
                        let title = if ru != detail { format!("{title}\n{ru}") } else { title };
                        (title, Some(hint.to_owned()))
                    },
                    _ => (display_ru(&text), help.map(display_ru)),
                };
                egui::Frame::group(ui.style()).stroke(egui::Stroke::new(1.0, color)).inner_margin(10.0).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    copy_menu(&ui.add(egui::Label::new(RichText::new(&text).color(color).strong()).wrap()), &text);
                    if let Some(h) = help {
                        ui.add_space(4.0);
                        copy_menu(&ui.add(egui::Label::new(RichText::new(format!("Что делать — {h}"))).wrap()), &h);
                    }
                });
            }

            if log.is_empty() {
                return;
            }
            egui::CollapsingHeader::new("Подробности").default_open(true).show(ui, |ui| {
                if ui.small_button("Копировать оригинал").clicked() {
                    ui.ctx().copy_text(log.to_string());
                }
                egui::ScrollArea::vertical().stick_to_bottom(true).auto_shrink([false, false]).show(ui, |ui| {
                    let r = ui.add(egui::Label::new(RichText::new(log_ru(&log)).monospace().size(12.0)).wrap());
                    copy_menu(&r, log.as_str());
                });
            });
        });
    }
}

#[cfg(windows)]
#[link(name = "kernel32")]
extern "system" {
    fn CreateMutexW(attr: *const u8, owner: i32, name: *const u16) -> *mut u8;
    fn GetLastError() -> u32;
}

/// right-click on a text that cannot be typed in: Copy takes all of it
fn copy_menu(r: &egui::Response, text: &str) {
    r.context_menu(|ui| {
        if ui.add_enabled(!text.is_empty(), egui::Button::new("Копировать")).clicked() {
            ui.ctx().copy_text(text.to_string());
            ui.close();
        }
    });
}

/// a text box with a right-click menu (Ctrl+C / Ctrl+V it can by itself); hidden: a password shown as dots, never copied
fn text_box(ui: &mut egui::Ui, text: &mut String, hint: &str, width: f32, hidden: bool) -> egui::Response {
    let r = ui.add(egui::TextEdit::singleline(text).password(hidden).hint_text(hint).desired_width(width));
    r.context_menu(|ui| {
        if ui.add_enabled(!hidden && !text.is_empty(), egui::Button::new("Копировать")).clicked() {
            ui.ctx().copy_text(text.clone());
            ui.close();
        }
        if ui.button("Вставить").clicked() {
            r.request_focus();
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::RequestPaste);
            ui.close();
        }
        if ui.add_enabled(!text.is_empty(), egui::Button::new("Очистить")).clicked() {
            text.clear();
            ui.close();
        }
    });
    r
}

fn field(ui: &mut egui::Ui, text: &mut String, hint: &str, width: f32) {
    text_box(ui, text, hint, width, false);
}

/// a password box with a button that shows what was typed
fn secret(ui: &mut egui::Ui, text: &mut String, hint: &str, width: f32, show: &mut bool) {
    ui.horizontal(|ui| {
        text_box(ui, text, hint, width, !*show);
        if ui.button(if *show { "Скрыть" } else { "Показать" }).clicked() {
            *show = !*show;
        }
    });
}

#[cfg(windows)]
#[link(name = "user32")]
extern "system" {
    fn MessageBoxW(owner: *mut u8, text: *const u16, title: *const u16, kind: u32) -> i32;
}

/// set for the second try: the window with DirectX, after OpenGL could not open it (holds OpenGL's error)
const DIRECTX: &str = "NBT_WINDOW_DIRECTX";

/// the window did not open with OpenGL: try once more with DirectX, which every Windows 10 / 11 has (a program of its
/// own, as a window loop starts only once in each). Not there either: say so, never just end.
fn no_window(gl: &str) {
    let mut why = gl.to_string();
    if let Ok(first) = std::env::var(DIRECTX) {
        why = format!("OpenGL: {first}\nDirectX: {gl}");
    } else {
        // waits for it, so the "one window at a time" guard stays held
        match std::env::current_exe().and_then(|e| std::process::Command::new(e).env(DIRECTX, gl.replace('\0', " ")).status()) {
            Ok(_) => return, // it opened, or it said why not
            Err(e) => why = format!("{why}\nDirectX: {e}"),
        }
    }
    #[cfg(windows)]
    if crate::test_hook("NBT_GUI_SHOT").is_none() {
        let wide = |s: &str| s.encode_utf16().filter(|c| *c != 0).chain([0]).collect::<Vec<u16>>();
        let text = wide(&format!("Не удалось открыть окно на этом компьютере.\n\nЧто делать: установите новейший драйвер видеокарты с сайта производителя ноутбука, перезагрузите Windows и попробуйте снова. При удалённом рабочем столе запустите программу на самом ноутбуке.\n\n{why}"));
        unsafe { MessageBoxW(std::ptr::null_mut(), text.as_ptr(), wide("NBT CarPlay").as_ptr(), 0x10) }; // MB_ICONERROR
    }
}

/// one window at a time: two installs at once would write the same files
fn first_instance() -> bool {
    #[cfg(windows)]
    unsafe {
        let name: Vec<u16> = "Local\\nbt-aa-carplay-window".encode_utf16().chain([0]).collect();
        let h = CreateMutexW(std::ptr::null(), 0, name.as_ptr());
        return !(h.is_null() || GetLastError() == 183); // ERROR_ALREADY_EXISTS; the handle lives until exit
    }
    #[allow(unreachable_code)]
    true
}

pub fn run(exe_dir: PathBuf) {
    if std::env::var_os(DIRECTX).is_none() && crate::test_hook("NBT_GUI_SHOT").is_none() && !first_instance() { // test pictures run next to an open window
        return; // the window is already open
    }
    // left by a job that was ended by force: such a file can hold the Wi-Fi
    for f in std::fs::read_dir(std::env::temp_dir()).into_iter().flatten().flatten() {
        if f.file_name().to_str().is_some_and(|n| n.starts_with("nbt-sd-") && n.ends_with(".txt")) {
            let _ = std::fs::remove_file(f.path());
        }
    }
    let s = Arc::new(Mutex::new(Shared::default()));
    let dir = exe_dir.clone();
    let app = App { update: Arc::new(Mutex::new(Update::UpToDate)), password: Some(saved_password(&exe_dir)).filter(|p| !p.is_empty() && p != crate::ENTRYNAV2_PASSWORD).unwrap_or_else(|| crate::DEFAULT_PASSWORD.to_string()), remember: true, host_key: std::env::var("NBT_HOST_KEY").unwrap_or_default(), radxa_key: std::env::var("NBT_RADXA_HOST_KEY").unwrap_or_default(), exe_dir, confirm: None, close_warned: false, s: s.clone(), auto: None, tab: 0, wifi: String::new(), wifi_pw: String::new(), remote_addr: String::new(), remote_code: String::new(),
        card: Ok(String::new()), wifi_auto: true, wifi_read: None, wifi_saved: Vec::new(), wifi_note: None, show_wifi_pw: crate::test_hook("NBT_GUI_SHOWPW").is_some(), show_password: crate::test_hook("NBT_GUI_SHOWPW").is_some(),
        shot: crate::test_hook("NBT_GUI_SHOT").map(|p| (PathBuf::from(p), crate::test_hook("NBT_GUI_SHOT_REMOTE").is_some(), std::time::Instant::now())), shot_sent: false,
        en_carplay: crate::test_hook("NBT_GUI_CARPLAY").is_some(), evo_aa: crate::test_hook("NBT_GUI_EVOAA").is_some(), stick: Default::default(), unlock_file: String::new(), cic_cert: String::new(), cic_pkey: String::new(), cic_update: crate::test_hook("NBT_GUI_CICUP").is_some(), cic_rhd: false, cic_new: crate::test_hook("NBT_GUI_CICNEW").is_some(), cic_carplay: crate::test_hook("NBT_GUI_CICAA").is_none(), app_for: None, app_id: None, group: crate::test_hook("NBT_GUI_GROUP").and_then(|g| g.parse::<usize>().ok()).and_then(|g| Unit::ALL.get(g).copied()).unwrap_or(Unit::Nbt), seen_unit: None,
        unlock_then: crate::test_hook("NBT_GUI_UNLOCK").map(|_| &APPS[0]) };
    let mut app = app;
    app.auto = match crate::test_hook("NBT_GUI_TEST").as_deref() {
        Some("install") => Some("install"),
        Some("check") => Some("check"),
        Some("logs") => Some("logs"),
        Some("radxa-check") => Some("radxa-check"),
        _ => None,
    };
    if let Some(t) = crate::test_hook("NBT_GUI_TAB").and_then(|t| t.parse().ok()) {
        app.tab = t; // README pictures of another tab (tests only)
    }
    let test = app.auto.is_some();
    if app.auto == Some("radxa-check") {
        app.tab = 1;
    }
    if app.shot.as_ref().is_some_and(|s| s.1) {
        app.tab = 5;
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size(if crate::test_hook("NBT_GUI_SMALL").is_some() { [760.0, 560.0] } else { [900.0, 690.0] }).with_min_inner_size([760.0, 560.0]).with_title(concat!("NBT CarPlay ", env!("CARGO_PKG_VERSION"), " RU")).with_icon(icon()).with_active(!test),
        ..Default::default()
    };
    let shot = app.shot.as_ref().map(|s| s.0.with_extension("err"));
    let test = test || shot.is_some();
    let options = eframe::NativeOptions { viewport: options.viewport.with_active(!test), ..options };
    let directx = std::env::var_os(DIRECTX).is_some();
    let options = eframe::NativeOptions { renderer: if directx { eframe::Renderer::Wgpu } else { eframe::Renderer::Glow }, ..options };
    if !directx && crate::test_hook("NBT_GUI_NOGL").is_some() {
        return no_window("test: no OpenGL");
    }
    let r = eframe::run_native(
        TITLE,
        options,
        Box::new(move |cc| {
            if !test || crate::test_hook("NBT_GUI_PREFETCH").is_some() {
                keep_packages(s.clone(), cc.egui_ctx.clone(), dir);
            }
            look(&cc.egui_ctx);
            watch_car(s, cc.egui_ctx.clone());
            if !test || crate::test_hook("NBT_TEST_LATEST").is_some() {
                look_for_update(&app.update, &cc.egui_ctx);
            }
            Ok(Box::new(app))
        }),
    );
    if let Err(e) = r {
        if let Some(f) = shot {
            let _ = std::fs::write(f, e.to_string()); // tests: why no picture came
        }
        no_window(&e.to_string());
    }
}

/// a 32-bit top-down BMP (tests only: the README pictures, made into PNG afterwards)
fn save_bmp(path: &std::path::Path, img: &egui::ColorImage) -> std::io::Result<()> {
    let [w, h] = img.resolution();
    let data = (w * h * 4) as u32;
    let mut b = Vec::with_capacity(54 + data as usize);
    b.extend(b"BM");
    b.extend((54 + data).to_le_bytes());
    b.extend([0u8; 4]);
    b.extend(54u32.to_le_bytes());
    b.extend(40u32.to_le_bytes());
    b.extend((w as i32).to_le_bytes());
    b.extend((-(h as i32)).to_le_bytes());
    b.extend(1u16.to_le_bytes());
    b.extend(32u16.to_le_bytes());
    b.extend(0u32.to_le_bytes());
    b.extend(data.to_le_bytes());
    b.extend([0u8; 16]);
    for p in img.pixels() {
        b.extend([p.b(), p.g(), p.r(), 255]);
    }
    std::fs::write(path, b)
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Unit { Nbt, Evo, EntryNav2, Mgu }

/// what an app's row offers
#[derive(Clone, Copy, PartialEq)]
enum Btn {
    App,                                                         // Install / Remove over SSH (the job, with its checks)
    Pair((&'static str, &'static str), (&'static str, &'static str)), // two jobs: (action, label), the second asked twice
    Open(&'static str, &'static str),                            // its author's installer on this laptop: (action, label)
    InStore,                                                     // iDrive 7 / 8: picked in the mgu Store on the car
    BuiltIn,                                                     // comes with the row above
}

/// one add-on in the Apps list: its author's official release, installed unchanged (pinned and checked by the job)
struct AppEntry {
    id: &'static str, // also the Remove button's confirm key
    unit: Unit,
    name: &'static str,
    by: &'static str,
    url: &'static str,
    what: &'static str, // one line, always shown
    car: &'static str,  // In the car: where it shows, what it changes, how it comes off
    new: bool,
    carplay: bool,      // EntryNav2: Apple CarPlay
    android_auto: bool, // NBT EVO: Android Auto
    app: Option<&'static str>, // one of the more apps (extras.rs)
    btn: Btn,
    buy: Option<(&'static str, &'static str)>, // the one part it needs: (label, its maker's page)
    page: Option<&'static str>, // its author's own page
}

macro_rules! app {
    ($id:literal, $unit:ident, $name:literal, $by:literal, $url:expr, $what:literal, $car:literal $(, $k:ident: $v:expr)*) => {
        AppEntry { id: $id, unit: Unit::$unit, name: $name, by: $by, url: $url, what: $what, car: $car $(, $k: $v)*,
            ..AppEntry::BASE }
    };
}

impl AppEntry {
    /// a repair, not an app: folded away under Fixes
    fn is_fix(&self) -> bool {
        matches!(self.id, "app-nbt-off" | "app-nbt-knob" | "app-nbt-online")
    }
    const BASE: AppEntry = AppEntry { id: "", unit: Unit::Nbt, name: "", by: "", url: "", what: "", car: "", new: false,
        carplay: false, android_auto: false, app: None, btn: Btn::App, buy: None, page: None };

    /// never proven on a real iDrive 6 / 7 head unit by us: every row but the original NBT's (owner, 2026-12-20)
    fn early(&self) -> bool {
        self.unit != Unit::Nbt
    }

    /// the people in `by`, without the project names in brackets: "Oğuz Karcan (EntryNav2-CarPlay)" -> "Oğuz Karcan"
    fn author(&self) -> String {
        self.by.split('(').map(|p| p.split_once(')').map_or(p, |(_, rest)| rest)).map(str::trim_end).collect()
    }
}

/// shown on every early row, and the same words in the README (a test keeps the two alike)
const EARLY: &str = "Ранний доступ. На iDrive 6/7 пока не проверено";
const IDRIVE7_APPS: &str = "https://github.com/cauliflowermossgrape/idrive7-apps";
const MGU_STORE: &str = "https://github.com/robertnisipeanu/mgu-store";

static APPS: [AppEntry; 27] = [
    app!("app-nbt", Nbt, "CarPlay + Android Auto", "valinet, JayJay3071, nanaisu (nbt-aacp)", UPSTREAM,
        "Apple CarPlay и Android Auto на экране NBT, по кабелю или без него, с управлением через iDrive и кнопки руля.",
        "В HU_NBT включите REMOTE_HMI. TERMINAL_UI не меняйте: после его включения в некоторых автомобилях экран iDrive стал чёрным. После установки NBT перезапустится. Оставьте зажигание включённым на 2 минуты. Затем один раз отметьте телефон, также после обновления: подключите его к USB подлокотника (iPhone разблокируйте, нажмите «Доверять»), удерживайте BACK, нажмите OPTION, Settings > Connections > Wired. ПО BMW сохраняется, прежняя версия остаётся рядом с новой. При удалении файлы приложения удаляются и NBT перезапускается."),
    app!("app-nbt-wireless", Nbt, "Беспроводной режим", "valinet, JayJay3071, nanaisu (nbt-aacp)", UPSTREAM,
        "Входит в CarPlay + Android Auto выше. Нужен USB-адаптер Wi-Fi. Подходят: TP-Link Archer T2U Nano, T3U, T3U Nano, Mercusys MA30N. Не подходят: Archer T2U, T2U Plus, T2U v3, T3U Plus, T2UB Nano.",
        "Новая функция, владельцы ещё проверяют её. Не уверены, какой у вас адаптер? Вставьте его в ПК: Диспетчер устройств > адаптер > Свойства > Сведения > ИД оборудования. Подходят VID_2357 с PID_011E (T2U Nano), PID_012D (T3U) или PID_012E (T3U Nano) и VID_2C4E с PID_010A (MA30N). SSH должен работать без флешки (постоянный SSH в «NBT — открыть SSH»): адаптеру нужен этот USB. 1. Вставьте адаптер прямо в USB подлокотника, без концентратора, и оставьте его там. 2. Подключите телефон к Bluetooth автомобиля; Bluetooth и Wi-Fi в телефоне включены. 3. Удерживайте BACK, нажмите OPTION, Settings > Connections > Wireless и отметьте телефон. 4. Подождите полминуты. Дальше телефон подключается сам. Приставки «wireless CarPlay» в NBT не работают. Старое дополнение nbt-wireless удаляется само при установке выше.",
        new: true, buy: Some(("Купить адаптер TP-Link Archer T3U Nano (AC1300)", ADAPTER)), btn: Btn::BuiltIn),
    app!("app-nbt-mynbt", Nbt, "Выбор приложений myNBT", "Kammelleon (myNBT-iD4-Apps)", MYNBT,
        "В разделе «Информация об автомобиле» появятся спортивные приборы, таймер разгона, данные поездки и расхода, перегрузки, температуры, наддув, параметры тюнинга, ошибки и xDrive.",
        "Включите REMOTE_HMI в HU_NBT, TERMINAL_UI не меняйте. В проверенном менеджере автора выберите Auto-connect, введите пароль root, нажмите Connect, выберите приложение, затем Install и Restart NBT. Оставьте зажигание включённым на 2 минуты. Удаление через тот же менеджер. Не выбирайте Android Auto and CarPlay, иначе текущий CarPlay будет заменён. Совместная работа пока не проверена.",
        new: true, btn: Btn::Open("mynbt-apps", "Открыть менеджер")),
    app!("app-nbt-off", Nbt, "NBT постоянно перезапускается", "esysmax", ESYSMAX,
        "Сначала отключите телефон и адаптер Wi-Fi. Не помогло? Подготовьте эту флешку: пока она вставлена, iDrive запускается без CarPlay.",
        "Вставьте флешку FAT32 в ноутбук и нажмите кнопку: добавится один маленький файл (disable_aacp.txt), остальное на флешке не меняется. В автомобиле вставьте её в USB NBT, затем нажмите «Перезагрузить ГУ» (кабель ENET, SSH не нужен) или удерживайте ручку громкости, пока iDrive не выключится и не запустится снова. Нет реакции? Заприте машину и уберите ключ на 10–30 минут. Затем нажмите «Удалить». Авторы CarPlay ещё не проверяли эту флешку в автомобиле. Без телефона и флешек удаление тоже работает, если iDrive остаётся включённым хотя бы минуту.",
        new: true, btn: Btn::Open("off-stick", "Создать флешку")),
    app!("app-nbt-knob", Nbt, "Контроллер iDrive", "esysmax", ESYSMAX,
        "Только если CarPlay работает, но контроллер iDrive в нём не реагирует (старое ПО NBT).",
        "Исправление добавляет строку настройки контроллера и перезапускает NBT. Проверьте iDrive в CarPlay. Отмена убирает строку и перезапускает ГУ.",
        btn: Btn::Pair(("knob-fix", "Исправить"), ("knob-unfix", "Отменить"))),
    app!("app-nbt-online", Nbt, "Онлайн-сервисы BMW", "esysmax", ESYSMAX,
        "Только если после открытия SSH с флешки перестали работать My BMW, дистанционная блокировка, BMW Online или автосинхронизация часов.",
        "Файл разблокировки с флешки остаётся на NBT и блокирует соединение BMW. Исправление отключает его запуск и перезапускает NBT, сохраняя CarPlay. Нужен постоянный SSH на порту 22, иначе операция остановится. Отмена возвращает файл в работу. Если SSH пропал, снова используйте флешку.",
        new: true, btn: Btn::Pair(("online-fix", "Исправить"), ("online-undo", "Отменить"))),
    app!("app-evo-ssh", Evo, "Включить SSH один раз", "Xayanix (nbt-evo-ssh-unlocker)", "https://github.com/Xayanix/nbt-evo-ssh-unlocker",
        "Утилита автора включает SSH для root через ENET. Программа сначала проверит версию ПО NBT EVO. Поддерживается только 007.xxx.",
        "Сначала проверяется версия ПО без записи. Поддерживается только 007.xxx, на других версиях файл утилиты помешает запуску ГУ. Проверенная утилита требует Python 3. Подключите зарядное устройство к АКБ. В утилите выберите Offline self-test, Detect, Test (показывает VIN), I understand the risk, Unlock SSH и введите UNLOCK. После перезапуска (около 50 с) оставьте пароль root пустым и нажмите «Проверить». Для возврата используйте Restore factory (revert). Коды FSC сохраняются.",
        new: true, btn: Btn::Open("evo-ssh", "Утилита SSH")),
    app!("app-evo-bavssh", Evo, "SSH до перезагрузки", "ssh.bavarian-aa.uk (Bavarian SSH Client, free)", BAVSSH,
        "Бесплатный клиент находит автомобиль по ENET и открывает SSH до следующей перезагрузки.",
        "Откроется проверенная оригинальная программа автора без Python. При предупреждении Windows доступны «Подробнее» и «Выполнить в любом случае». Оставьте Car IP пустым и выберите Enable SSH. После перезапуска SSH закрывается, перед новой установкой откройте снова. Оставьте пароль root пустым и нажмите «Проверить». Клиент бесплатен, продажа является мошенничеством.",
        new: true, btn: Btn::Open("bav-ssh", "Клиент SSH")),
    app!("app-evo-cpa", Evo, "Расширенные настройки CarPlay", "st1ng (nbtevo-carplay-advanced)", NBTEVO,
        "Полноэкранный CarPlay, управление через iDrive, подсказки на панели приборов и HUD.",
        "CarPlay должен уже работать. После установки iDrive перезапустится. Расширенные настройки CarPlay и Android Auto несовместимы. Сначала удалите другое приложение. Удаление перезапускает iDrive."),
    app!("app-evo-aa", Evo, "Android Auto", "nanaisu (NBT-AAD)", NBTAAD,
        "Android Auto через Wi-Fi системы CarPlay. CarPlay должен уже работать.",
        "Подключите Android как для беспроводного CarPlay. Устанавливаются Android Auto, меню и правило брандмауэра. Удаление возвращает исходный файл брандмауэра. Выберите одно приложение — расширенные настройки CarPlay или Android Auto.",
        new: true, android_auto: true),
    app!("app-evo-id4", Evo, "NBT Evo ID4 (только iDrive 4)", "Kordoff @ Cars Done (NBT-EVO-ID4-AACP)", EVOID4,
        "Для NBT EVO, на котором ещё стоит iDrive 4: Android Auto и Apple CarPlay, по кабелю или без него. Совсем новое.",
        "Программа проверяет, что это действительно iDrive 4, и на другие ГУ ничего не устанавливает. SSH должен быть открыт. После установки ГУ перезапускается: около минуты нет экрана, парктроников и камеры, поэтому стойте на месте. Затем подключите телефон к Bluetooth автомобиля: Multimedia > Android Auto или Apple CarPlay > Open. Для беспроводного режима нужна антенна Wi-Fi автомобиля. Добавляются две собственные папки, файлы BMW не меняются. Удаление убирает их, затем выключите и включите зажигание. Автор называет 1.6 тестовой версией; три владельца сообщили, что CarPlay по кабелю с ней работает. Мы проверяли её только на симуляторе ГУ.",
        new: true, app: Some(crate::evoid4::APP)),
    app!("app-evo-hud", Evo, "HUD Plus", "LeongKY (HUD Plus)", HUDPLUS,
        "Дополнительные страницы штатного HUD с индикатором переключения передач, навигацией и данными движения.",
        "Проверено на X5 F15 и 3 Series F30. Конфигурация HUD определяется автоматически. После перезапуска iDrive откройте «Мой автомобиль» → HUD Plus и включите HUD+ Enable. Перед обновлением или удалением снимите флажок. Удаление сохраняет настройки и перезапускает iDrive.",
        new: true, app: Some("hudplus")),
    app!("app-evo-id6", Evo, "Выбор приложений ID6", "CalgonDD (Custom-ID6-Apps)", ID6APPS,
        "18 приложений в разделе «Мой автомобиль», 36 тем. Наддув, переключение передач, температуры, шины, ошибки, история обслуживания, разгон 0–100 и другое. Для iDrive 6.",
        "При первом запуске проверенного установщика автора потребуется около 780 МБ. Загрузите дома. Нажмите Find car для определения пароля и размера экрана, добавьте приложения, нажмите Install и перезапустите iDrive регулятором громкости. Удаление через тот же установщик. Оставьте Strobe (MStrobe) и MApps выключенными, они вызывают мигание внешних огней. Тестовые xDrive и DPF меняют работу xDrive и сажевого фильтра.",
        new: true, btn: Btn::Open("id6-installer", "Установщик")),
    app!("app-en-aa", EntryNav2, "Android Auto", "Jiraiya43 (EntryNav2-Android-Auto)", ENTRYNAV2,
        "Android Auto на экране EntryNav2.",
        "Подключите Android к USB автомобиля. Можно использовать вместе с Apple CarPlay. Перед обновлением остановите Android Auto в iDrive («Медиа» → Android Auto). Удаление убирает файлы и перезапускает ГУ."),
    app!("app-en-cp", EntryNav2, "Apple CarPlay", "Oğuz Karcan (EntryNav2-CarPlay)", ENCARPLAY,
        "Apple CarPlay на экране EntryNav2 через USB. Автор продолжает тестирование.",
        "Подключите разблокированный iPhone к USB автомобиля и нажмите «Доверять». Совместимо с Android Auto. Удаление убирает файлы и перезапускает ГУ.",
        new: true, carplay: true, page: Some(crate::encarplay::PROJECT)),
    app!("app-en-boost", EntryNav2, "BoostDeck", "CallMeLewis (EntryNav-Apps)", ENAPPS,
        "Восемь показателей двигателя в реальном времени, включая наддув, состав смеси и температуры. Разработано на B58.",
        "При неудачной предварительной проверке установка отменяется с указанием причины. После перезапуска откройте «Мой автомобиль» → BoostDeck. Только чтение. При удалении настройки сохраняются.",
        new: true, app: Some("boostdeck")),
    app!("app-en-shift", EntryNav2, "ShiftDeck", "CallMeLewis (EntryNav-Apps)", ENAPPS,
        "Шкала оборотов с индикаторами переключения и скорость.",
        "Сначала выполняется проверка. После перезапуска откройте «Мой автомобиль» → ShiftDeck. Только чтение. При удалении настройки сохраняются.",
        new: true, app: Some("shiftdeck")),
    app!("app-en-codes", EntryNav2, "Ошибки двигателя", "CallMeLewis (EntryNav-Apps)", ENAPPS,
        "Просмотр и сброс ошибок двигателя на экране.",
        "После проверки и перезапуска откройте «Мой автомобиль» → Engine Fault Codes. Перед сбросом прочитайте коды, они удаляются из блока двигателя. При удалении приложения настройки сохраняются.",
        new: true, app: Some("engine-codes")),
    app!("app-mgu-ssh", Mgu, "1. Включить SSH один раз", "cauliflowermossgrape (idrive7-8-ssh-root, MGU-SSH)",
        "https://github.com/cauliflowermossgrape/idrive7-8-ssh-root",
        "Утилита автора включает постоянный доступ root по SSH через ENET. Достаточно одного раза на ГУ.",
        "MGU-SSH запрашивает права администратора. Сохраните кодировку через preflight или E-Sys. Прошивка стирает кодировку ГУ и привязки Digital Key. Подключите зарядное устройство к АКБ, включите зажигание и подключите ENET. Автоматическая процедура прошивает ГУ, включает постоянный SSH и сохраняет ключ root для шага 2 в папке утилиты. При сбросе восстановите кодировку из копии через E-Sys. Не повторяйте прошивку. Если SSH не отвечает, используйте Enable (no flash), при зависании на экране программирования — Recovery → exit-prog. Не запускайте на циклически перезагружающемся ГУ.",
        new: true, btn: Btn::Open("mgu-ssh", "Утилита SSH")),
    app!("app-mgu-store", Mgu, "2. mgu Store для приложений ниже", "Robert Nisipeanu and IterioDev (mgu-store)", MGU_STORE,
        "Магазин на экране автомобиля. Здесь можно выбрать, установить, обновить и удалить приложения ниже.",
        "Установщику автора нужен интернет. Он найдёт ГУ через Wi-Fi автомобиля или ENET и использует ключ из шага 1 либо запросит файл. После установки магазина подтвердите перезапуск клавишей y. Магазин появится в приложениях. Удаление показывает список и запрашивает подтверждение удаления всех компонентов магазина. Ежедневную отправку анонимной статистики можно отключить в Store → Settings → Share usage statistics.",
        new: true, btn: Btn::Pair(("mgu-first-install", "Установщик"), ("mgu-uninstall", "Удалить"))),
    app!("app-mgu-redline", Mgu, "Обороты, перегрузки, таймеры, мощность", "cauliflowermossgrape (idrive7-apps)", IDRIVE7_APPS,
        "Обороты и индикаторы переключения (включая HUD), перегрузки, таймеры разгона и заездов, виртуальный диностенд, тест тормозов и прогрев масла.",
        "Магазин, источник idrive7-apps, iDrive 7. Собственный вывод графики при 60 кадрах/с. Используйте на стоянке или закрытой трассе.",
        new: true, btn: Btn::InStore),
    app!("app-mgu-vitals", Mgu, "M Vitals, Live Data, Service", "cauliflowermossgrape (idrive7-apps)", IDRIVE7_APPS,
        "Спортивные приборы, наддув, давление топлива, зажигание, пропуски, шины, свои экраны, поездки, обслуживание и данные коробки ZF 8HP.",
        "В магазине (idrive7-apps), iDrive 7. Только чтение данных.",
        new: true, btn: Btn::InStore),
    app!("app-mgu-edrive", Mgu, "eDrive", "cauliflowermossgrape (idrive7-apps)", IDRIVE7_APPS,
        "Подключаемые гибриды. Запас хода на электротяге, состояние батареи, журнал зарядки, мощность и температуры в реальном времени.",
        "В магазине (idrive7-apps), iDrive 7. Только чтение данных.",
        new: true, btn: Btn::InStore),
    app!("app-mgu-scan", Mgu, "Fault Scanner, Engine Config, Ambient", "cauliflowermossgrape (idrive7-apps)", IDRIVE7_APPS,
        "Ошибки всех блоков управления, настройка выпускной заслонки и цвета подсветки по режимам движения.",
        "Магазин, idrive7-apps, iDrive 7. Эти приложения отправляют команды автомобилю. Fault Scanner очищает ошибки всех блоков после двух подтверждений. Сначала прочитайте коды. В Engine Config управление выпускной заслонкой выключено (Disarmed) до активации. Ambient меняет только цвет подсветки.",
        new: true, btn: Btn::InStore),
    app!("app-mgu-doom", Mgu, "Doom", "cauliflowermossgrape (idrive7-apps)", IDRIVE7_APPS,
        "Doom с бесплатными уровнями Freedoom. Только на стоянке.",
        "Магазин, idrive7-apps, iDrive 7. После установки ГУ перезапустится для управления игрой через iDrive.",
        new: true, btn: Btn::InStore),
    app!("app-mgu-maps", Mgu, "Карты на панели приборов", "Robert Nisipeanu (idrive-apps)", "https://github.com/robertnisipeanu/idrive-apps",
        "Карты CarPlay или Android Auto с телефона на панели приборов и HUD (экспериментально).",
        "Магазин, источник idrive-apps, iDrive 7 и 8. По запросу перезапустите ГУ. В настройках автомобиля выберите «Панель приборов» → «Центральная область» → «Карта». Изменяет CarPlay и по возможности Android Auto на ГУ. Удаление через магазин отменяет изменения.",
        new: true, btn: Btn::InStore),
    app!("app-mgu-more", Mgu, "car-apps, System Monitor", "IterioDev (car-apps), hexlay (idrive7-system-monitor)", "https://github.com/IterioDev/car-apps",
        "Дополнительные приложения и инструменты. car-apps в основном для iDrive 8, System Monitor для контроля нагрузки ГУ iDrive 7.",
        "Оба источника встроены в магазин. Другие источники GitHub добавляются через Sources → Add source.",
        new: true, btn: Btn::InStore),
];

impl Unit {
    const ALL: [Unit; 4] = [Unit::Nbt, Unit::Evo, Unit::EntryNav2, Unit::Mgu];
    fn arg(self) -> &'static str {
        match self { Unit::Nbt => "nbt", Unit::Evo => "evo", Unit::EntryNav2 => "entrynav2", Unit::Mgu => "mgu" }
    }
    fn note(self) -> &'static str {
        match self {
            Unit::Nbt => "BMW и MINI. Кабель ENET. Если SSH закрыт, при установке понадобится флешка.",
            Unit::Evo => "Кабель ENET. Если SSH закрыт, выберите один из первых двух вариантов. Если открыт, укажите пароль root ниже.",
            Unit::EntryNav2 => "Кабель ENET. SSH должен быть открыт. Программа попробует стандартный пароль EntryNav2. Другой пароль от BMW или разблокировки SSH укажите ниже.",
            Unit::Mgu => "ГУ MGU. Сначала включите SSH один раз в первой строке, затем установите mgu Store. Приложения выбираются на экране автомобиля.",
        }
    }
    fn years(self) -> &'static str {
        match self {
            Unit::Nbt => "iDrive 4, 2013–2016", Unit::Evo => "iDrive 5 и 6, 2016–2019; иногда iDrive 4",
            Unit::EntryNav2 => "iDrive 6 Entry, серии F и G", Unit::Mgu => "большинство G с 2019 г.",
        }
    }
    /// what must be right before the first Install
    fn before(self) -> &'static [&'static str] {
        match self {
            Unit::Nbt => &[
                "1. Подключите ноутбук Windows к питанию и соедините его кабелем ENET с разъёмом OBD автомобиля.",
                "2. Проверьте заряд АКБ или подключите зарядное устройство. Включите зажигание и дождитесь запуска iDrive.",
                "3. Откройте SSH через «NBT — открыть SSH» (флешка с файлом HU Tool в USB подлокотника) или FeatureInstaller (FC).",
                "4. Сохраните кодировку в E-Sys. В HU_NBT включите REMOTE_HMI. TERMINAL_UI не меняйте: после его включения в некоторых автомобилях экран iDrive стал чёрным.",
                "5. Нажмите «Проверить», затем «Установить» у приложения. После перезапуска оставьте зажигание включённым на 2 минуты.",
                "6. Извлеките флешку, подключите разблокированный iPhone и нажмите «Доверять». Первое подключение занимает до 3 минут.",
            ],
            Unit::Evo => &[
                "1. Подключите ноутбук Windows к питанию, ENET к OBD. Проверьте АКБ, включите зажигание и дождитесь запуска iDrive.",
                "2. iDrive 5 и 6: только для автомобилей с работающим CarPlay, установщик его не активирует. iDrive 4: только NBT Evo ID4.",
                "3. Расширенные настройки CarPlay и Android Auto несовместимы. Перед сменой нажмите «Удалить» у текущего приложения.",
                "4. Откройте SSH одним из первых двух способов и введите пароль root выше.",
            ],
            Unit::EntryNav2 => &[
                "1. Подключите ноутбук Windows к питанию, ENET к OBD. Проверьте АКБ, включите зажигание и дождитесь запуска iDrive.",
                "2. SSH должен быть открыт. Программа попробует стандартный пароль EntryNav2. Свой пароль введите выше.",
                "3. Android Auto и Apple CarPlay могут быть установлены одновременно. Сначала остановите работающий Android Auto в iDrive («Медиа» → Android Auto).",
            ],
            Unit::Mgu => &["Каждая кнопка открывает отдельное окно установщика автора. Он найдёт автомобиль и запросит нужные данные."],
        }
    }
    fn short(self) -> &'static str {
        match self { Unit::Nbt => "NBT", Unit::Evo => "NBT EVO", Unit::EntryNav2 => "EntryNav2", Unit::Mgu => "iDrive 7 / 8" }
    }
}

impl Unit {
    fn name(self) -> &'static str {
        match self {
            Unit::Nbt => "NBT (iDrive 4)", Unit::Evo => "NBT EVO (iDrive 5/6)", Unit::EntryNav2 => "EntryNav2",
            Unit::Mgu => "iDrive 7/8 (MGU)",
        }
    }
}

/// the default password to show for the picked head unit; None: keep the box (typed, saved or left empty)
fn default_for(g: Unit, now: &str) -> Option<&'static str> {
    let d = match g {
        Unit::Nbt | Unit::Evo => crate::DEFAULT_PASSWORD,
        Unit::EntryNav2 => crate::ENTRYNAV2_PASSWORD,
        Unit::Mgu => return None,
    };
    [crate::DEFAULT_PASSWORD, crate::ENTRYNAV2_PASSWORD].contains(&now).then_some(d)
}

/// which head unit the last job saw, from its own lines (None before the first job)
fn unit_kind(log: &str) -> Option<Unit> {
    if log.contains("NBT EVO head unit") {
        Some(Unit::Evo)
    } else if log.contains("EntryNav2 head unit") {
        Some(Unit::EntryNav2)
    } else if log.contains("parts of an NBT EVO") {
        None // an NBT EVO the NBT check refused: not an NBT, whatever it printed before
    } else if log.contains("System: QNX") {
        Some(Unit::Nbt)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn russian_templates_preserve_values() {
        for &(key, ru) in super::catalogue_ru() {
            assert_eq!(key.matches('§').count(), ru.matches('§').count(), "{key}");
            assert_eq!(super::render_ru(&key.replace('§', "ABC"), key, ru).unwrap(), ru.replace('§', "ABC"), "{key}");
        }
    }

    #[test]
    fn russian_messages_keep_raw_log() {
        let log = "  card Writing 50%\nERROR: No connection: no head unit answered on the ENET cable (looked at 169.254.1.2). Cable in, ignition on, iDrive started?\nERROR CODE: E11\n";
        let view = super::log_ru(log);
        assert!(view.contains("50%") && view.contains("ГУ не ответило") && view.contains("169.254.1.2") && view.contains("E11"), "{view}");
        assert!(log.starts_with("  card Writing 50%"));
        assert_eq!(super::display_ru("Found the head unit at 169.254.1.2:22"), "ГУ найдено на 169.254.1.2:22");
        assert_eq!(super::display_ru("  raw: SSH-2.0"), "  raw: SSH-2.0");
        assert_eq!(super::display_ru("write  path with spaces  123 bytes"), "Запись path with spaces — 123 байт");
    }

    /// a password box in a window of its own, driven by clicks as a person does
    #[test]
    fn password_shows_copies_and_pastes() {
        use super::egui::{self, Event, OutputCommand, Pos2, ViewportCommand};
        let (ctx, mut text, mut show) = (egui::Context::default(), "abc".to_string(), false);
        let frame = |events: Vec<Event>, text: &mut String, show: &mut bool| {
            let input = egui::RawInput { events, screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, egui::vec2(600.0, 400.0))), ..Default::default() };
            #[allow(deprecated)]
            let mut out = ctx.run_ui(input, |ui| super::secret(ui, text, "", 200.0, show));
            out.textures_delta.clear();
            let mut at = std::collections::HashMap::new();
            fn walk(s: &egui::Shape, at: &mut std::collections::HashMap<String, Pos2>) {
                match s {
                    egui::Shape::Text(t) => { at.insert(t.galley.text().to_string(), t.pos + t.galley.size() / 2.0); }
                    egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, at)),
                    _ => {}
                }
            }
            out.shapes.iter().for_each(|s| walk(&s.shape, &mut at));
            let copied = out.platform_output.commands.iter().find_map(|c| if let OutputCommand::CopyText(t) = c { Some(t.clone()) } else { None });
            let paste = out.viewport_output.values().any(|v| v.commands.contains(&ViewportCommand::RequestPaste));
            (at, copied, paste)
        };
        let click = |pos: Pos2, button| [true, false].map(|pressed| vec![Event::PointerMoved(pos), Event::PointerButton { pos, button, pressed, modifiers: Default::default() }]);
        let (left, right) = (egui::PointerButton::Primary, egui::PointerButton::Secondary);
        frame(vec![], &mut text, &mut show);
        let press = |label: &str, button, text: &mut String, show: &mut bool| {
            let (at, ..) = frame(vec![], text, show);
            let pos = *at.iter().find(|(t, _)| t.as_str() == label).unwrap_or_else(|| panic!("{label} not on screen: {:?}", at.keys())).1;
            let (mut copied, mut paste) = (None, false);
            for e in click(pos, button).into_iter().chain([vec![], vec![]]) {
                let (_, c, p) = frame(e, text, show);
                copied = copied.or(c);
                paste |= p;
            }
            (copied, paste)
        };
        let dots = "\u{2022}".repeat(3);
        press(&dots, right, &mut text, &mut show);
        assert_eq!(press("Копировать", left, &mut text, &mut show).0, None); // hidden: not copied
        press("Показать", left, &mut text, &mut show);
        assert!(show);
        press("abc", right, &mut text, &mut show);
        assert_eq!(press("Копировать", left, &mut text, &mut show).0.as_deref(), Some("abc"));
        press("abc", right, &mut text, &mut show);
        assert!(press("Вставить", left, &mut text, &mut show).1);
        frame(vec![Event::Paste("XY".into())], &mut text, &mut show); // what Windows sends back
        assert!(text.contains("XY"), "{text}");
        press("Скрыть", left, &mut text, &mut show);
        assert!(!show);
    }

    #[test]
    fn unlock_then_install_steps() {
        use super::unlock_step as u;
        assert_eq!(u(None, false, "", false), None); // waiting for the stick's SSH
        assert_eq!(u(Some(31), false, "", false), Some("ssh-open"));
        assert_eq!(u(Some(31), true, "ssh-open", false), None); // running
        assert_eq!(u(Some(31), false, "ssh-open", true), Some("install")); // stored or not: Install works on port 31
        assert_eq!(u(None, false, "ssh-open", true), Some("install")); // the unit restarted: Install looks for it
        assert_eq!(u(Some(22), false, "check", true), Some("install")); // SSH open already
    }

    #[test]
    fn early_access_rows() {
        use super::{Unit, APPS, EARLY};
        // every NBT EVO, EntryNav2 and iDrive 7/8 row says it; the original NBT's rows do not
        assert!(APPS.iter().all(|a| a.early() == (a.unit != Unit::Nbt)));
        assert_eq!(APPS.iter().filter(|a| a.early()).count(), 21);
        let readme = include_str!("../README.md");
        assert!(readme.matches(EARLY).count() >= 6, "the README names the early-access line at the top and in each iDrive 6/7 section");
    }

    #[test]
    fn update_from_githubs_answer() {
        use super::{update_from, Update};
        let tag = |v: &str| format!("https://github.com/kdrcoding/bmw-headunit-carplay/releases/tag/v{v}");
        assert_eq!(update_from(&tag("1.1.10"), "1.1.9"), Update::New("1.1.10".into()));
        assert_eq!(update_from(&tag("1.1.4"), "1.1.4"), Update::UpToDate);
        assert_eq!(update_from(&tag("1.1.4"), "1.2.0"), Update::UpToDate); // a test build
        for bad in ["", "https://hotel.example/login", &tag("1.1"), &tag("1.1.5/../x")] {
            assert_eq!(update_from(bad, "1.1.4"), Update::NoAnswer, "{bad}");
        }
    }

    #[test]
    fn password_box_follows_the_head_unit() {
        use super::{default_for, Unit};
        use crate::{DEFAULT_PASSWORD as NBT, ENTRYNAV2_PASSWORD as EN2};
        assert_eq!(default_for(Unit::EntryNav2, NBT), Some(EN2));
        assert_eq!(default_for(Unit::Nbt, EN2), Some(NBT));
        assert_eq!(default_for(Unit::Evo, EN2), Some(NBT));
        assert_eq!(default_for(Unit::Mgu, EN2), None);
        assert_eq!(default_for(Unit::EntryNav2, "my own"), None); // typed or saved: never replaced
        assert_eq!(default_for(Unit::EntryNav2, ""), None); // left empty on purpose (FeatureInstaller)
    }

    #[test]
    fn unit_kind_from_the_log() {
        use super::{unit_kind, Unit};
        assert_eq!(unit_kind(""), None);
        assert_eq!(unit_kind("System: QNX 6.5.0\n  ok      HMI data directory"), Some(Unit::Nbt));
        assert_eq!(unit_kind("System: QNX 6.5.0\nERROR: This head unit has parts of an NBT EVO"), None);
        assert_eq!(unit_kind("NBT EVO head unit: Android Auto 1.9.134"), Some(Unit::Evo));
        assert_eq!(unit_kind("EntryNav2 head unit: Android Auto 1.0.0"), Some(Unit::EntryNav2));
    }

    #[test]
    fn remote_address_and_code() {
        assert_eq!(super::remote_target(" 100.64.1.2 ", "482913"), Some(("100.64.1.2".into(), 2222, "482913".into())));
        assert_eq!(super::remote_target("100.64.1.2:2290", "000001"), Some(("100.64.1.2".into(), 2290, "000001".into())));
        for (addr, code) in [(":2290", "123456"), ("host:0", "123456"), ("host:no", "123456"), ("host", "12345"), ("host", "12345x")] {
            assert!(super::remote_target(addr, code).is_none());
        }
        assert_eq!(super::remote_target("100.64.1.2", " "), None); // both needed, else the car on this laptop's cable
        assert_eq!(super::remote_target("100.64.1.2:x", "1"), None);
    }
    #[test]
    fn progress_counts_files() {
        assert_eq!(super::progress("nothing"), None);
        let mut l = String::from("SD card: X\n");
        for p in ["  card Writing 1%", "  card Writing 50%"] {
            super::push_line(&mut l, p);
        }
        assert_eq!((l.as_str(), super::progress(&l)), ("SD card: X\n  card Writing 50%\n", Some(0.5)));
        let log = "Package v1, 4 files\n  write a 1 bytes\n  same  b 2 bytes\n";
        assert_eq!(super::progress(log), Some(0.5));
        assert_eq!(super::progress("Package v1, 1 files\n  write a\n  write b\n"), Some(1.0));
    }
}

/// "2026-12-15 18:04:05" without a date crate (days -> civil date, Howard Hinnant's algorithm)
fn utc_now() -> String {
    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let (days, rem) = ((t / 86_400) as i64, t % 86_400);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02} {:02}:{:02}:{:02}", rem / 3600, rem / 60 % 60, rem % 60)
}
