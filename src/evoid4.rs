// SPDX-License-Identifier: GPL-3.0-only
//! NBT EVO that still has iDrive 4: Android Auto and Apple CarPlay, NBT Evo ID4 by Kordoff @ Cars Done
//! (https://github.com/cars-done/NBT-EVO-ID4-AACP). Its official "manual" zip is downloaded on click and checked, never
//! changed and never bundled. The steps are those of the author's own installer (installer/headunit.py, GPL-3.0-only,
//! Copyright (C) 2026 Kordoff @ Cars Done), rewritten in Rust: every file is copied next to the old one and read back, only
//! then are they switched over by renaming, then all are read once more. Everything goes into two folders in iDrive's
//! writable data; nothing of BMW's is changed. SSH answers on hu-jacinto; iDrive's board hu-omap is reached under /net/hu-omap.
//! Every command is a fixed text: nothing typed or read from the car goes into one. Never /sbin/shutdown on a head unit.
use crate::{ask, nbtevo::fetch, official_package, Nbt, Opts, Package, LINK, R};
use std::io::{Read, Write};
use std::path::Path;

pub const APP: &str = "id4";
pub const VERSION: &str = "1.6 pre-release";
pub const PACKAGE: Package = Package {
    prefix: "nbt-evo-id4-",
    ext: ".zip",
    file: "NBT-Evo-ID4-1.6-pre-release-manual.zip",
    url: "https://github.com/cars-done/NBT-EVO-ID4-AACP/releases/download/v1.6-pre-release/NBT-Evo-ID4-1.6-pre-release-manual.zip",
    sha256: "f7fe01e9e6e42622fd51430bdb3c8e0efb2bc57a392c57a61e7e831a5c159716",
    sha_hook: "NBT_TEST_ID4_SHA256",
    url_hook: "NBT_ID4_URL",
    what: "NBT Evo ID4 package (NBT EVO with iDrive 4)",
};
const OMAP: &str = "/net/hu-omap";
const ON: &str = "on -f /net/hu-omap";
/// on hu-omap this is also /var/opt/hmi/data/rw
const DATA: &str = "/fs/sda1/opt/hmi/data/ID4";
const PLUGINS: &str = "/fs/sda1/opt/hmi/data/ID4/Plugins";
const FOLDERS: [&str; 2] = ["NbtAad4", "NbtCarPlay4"];
/// the author's mark: only folders with it are this project's
const MARKER: &str = ".installed-by-nbt-aad";
/// there while the car's own hotspot settings are not back
const HOTSPOT_COPY: &str = "NbtAad4/ap.bak";
/// in the order in which they are switched over: iDrive looks for .manifest, so those two come last
const FILES: [&str; 13] = ["NbtAad4/nbt-aad-id4", "NbtAad4/nbt-carplay", "NbtAad4/aa.sh",
    "NbtAad4/libNbtAad4.so", "NbtCarPlay4/libNbtCarPlay4.so", "NbtAad4/NbtAad4.xml", "NbtCarPlay4/NbtCarPlay4.xml",
    "NbtAad4/NbtAad4_ALL_Texts.zip", "NbtCarPlay4/NbtCarPlay4_ALL_Texts.zip",
    "NbtAad4/NbtAad4_ALL_Images.zip", "NbtCarPlay4/NbtCarPlay4_ALL_Images.zip",
    "NbtAad4/NbtAad4.manifest", "NbtCarPlay4/NbtCarPlay4.manifest"];
/// head unit software its author or owners reported it on
const KNOWN: [&str; 5] = ["NBTevo_D15252I", "NBTevo_E15351B", "NBTevo_E15413A", "NBTevo_E16202A", "NBTevo_E16382A"];
pub const NOT_ID4: &str = "NBT Evo ID4 is for an NBT EVO that still has iDrive 4, and this head unit is not one. Nothing was sent.";

type Files = Vec<(&'static str, Vec<u8>)>;

fn is_program(name: &str) -> bool {
    [".so", ".sh", "/nbt-aad-id4", "/nbt-carplay"].iter().any(|e| name.ends_with(e))
}

fn read_package(data: &[u8]) -> R<Files> {
    let bad = |what: String| format!("Payload damaged: the NBT Evo ID4 package {what}. Nothing was sent to the car.");
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(data)).map_err(|e| bad(format!("is not a zip ({e})")))?;
    let top = PACKAGE.file.trim_end_matches(".zip");
    FILES.iter().map(|name| {
        let mut d = Vec::new();
        z.by_name(&format!("{top}/{name}")).map_err(|_| bad(format!("has no {name}")))?
            .read_to_end(&mut d).map_err(|e| bad(format!("cannot be read ({e})")))?;
        if d.is_empty() { Err(bad(format!("has an empty {name}"))) } else { Ok((*name, d)) }
    }).collect()
}

/// An NBT EVO whose iDrive board has the iDrive 4 menu and not the iDrive 5 / 6 one. Reads only.
pub fn here(nbt: &Nbt) -> R<bool> {
    let out = nbt.read("echo S=$(uname -s); test -d /net/hu-omap/fs/sda0/opt/hmi/ID4 && echo EVO_ID4; \
        test -d /net/hu-omap/fs/sda0/opt/hmi/ID5 && echo EVO_ID5; test -d /opt/hmi/ID5 && echo EVO_ID5; true")?;
    let has = |k: &str| out.lines().any(|l| l.trim() == k);
    Ok(has("S=QNX") && has("EVO_ID4") && !has("EVO_ID5"))
}

fn has(nbt: &Nbt, kind: char, path: &str) -> R<bool> {
    // an answer either way, so a dropped link is never taken for "not there"
    let out = nbt.read(&format!("[ -{kind} {OMAP}{path} ] && echo YES || echo NO"))?;
    match out.lines().map(str::trim).rfind(|l| matches!(*l, "YES" | "NO")) {
        Some(a) => Ok(a == "YES"),
        None => Err(format!("{LINK} (no answer about {path})")),
    }
}

fn get(nbt: &Nbt, path: &str) -> R<Option<Vec<u8>>> {
    fetch(nbt, "", &format!("{OMAP}{path}"), 300)
}

fn text(nbt: &Nbt, path: &str) -> R<String> {
    Ok(String::from_utf8_lossy(&get(nbt, path)?.unwrap_or_default()).trim().to_string())
}

fn omap(nbt: &Nbt, cmd: &str) -> R<()> {
    nbt.run(&format!("{ON} {cmd}"), b"", true).map(|_| ())
}

/// the software's name, like NBTevo_E16382A (letters, digits and _ only)
fn software(version_file: &str) -> String {
    version_file.find("NBT").map_or("unknown".into(), |i| version_file[i..].chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect())
}

struct Unit { software: String, there: String, same: bool, crashed: bool }

/// what is on the head unit (reads only)
fn look(nbt: &Nbt, files: &Files) -> R<Unit> {
    let software = software(&text(nbt, "/fs/sda0/opt/sys/etc/nbt_version.txt")?);
    let mut there = text(nbt, &format!("{PLUGINS}/NbtAad4/VERSION"))?;
    if there.is_empty() && (has(nbt, 'e', &format!("{PLUGINS}/NbtAad4/aa.sh"))? || has(nbt, 'e', &format!("{PLUGINS}/NbtCarPlay4/NbtCarPlay4.manifest"))?) {
        there = "an unfinished or unknown version".into();
    }
    let mut same = there == VERSION;
    for (name, data) in files {
        same = same && get(nbt, &format!("{PLUGINS}/{name}"))?.as_ref() == Some(data);
    }
    let mut crashed = false;
    for f in FOLDERS {
        crashed = crashed || has(nbt, 'e', &format!("{PLUGINS}/{f}/crashed"))?;
    }
    Ok(Unit { software, there, same, crashed })
}

/// Err when this head unit lacks what the project needs
fn fits(nbt: &Nbt) -> R<()> {
    if !has(nbt, 'd', DATA)? || !has(nbt, 'e', "/fs/sda0/lib/libdce.so.1")? {
        return Err("This head unit has no iDrive 4 data folder or no video decoder: NBT Evo ID4 cannot work here. Nothing was installed.".into());
    }
    Ok(())
}

fn apple_chip(nbt: &Nbt) -> R<bool> {
    Ok(nbt.run(&format!("{ON} ls /dev/i2c/i2c_1/acp"), b"", false)?.0 == 0)
}

/// Software nobody has reported yet: the first Install stops and says so, the second one goes on (the author's installer asks)
fn accept(exe_dir: &Path, software: &str, force: bool) -> R<()> {
    let asked = exe_dir.join("id4-new-software.txt");
    if KNOWN.contains(&software) || force || std::fs::read_to_string(&asked).is_ok_and(|s| s == software) {
        return Ok(());
    }
    std::fs::write(&asked, software).map_err(|e| format!("cannot save {}: {e}", asked.display()))?;
    Err(format!("Nobody has reported NBT Evo ID4 on this head unit's software yet ({software}). Nothing was installed. \
        It was reported on {}. Want to be the first to try it, at your own risk? Then click Install once more.", KNOWN.join(", ")))
}

/// true when something was installed (then the head unit needs a restart)
fn install(o: &Opts, nbt: &Nbt, files: &Files) -> R<bool> {
    println!("NBT EVO head unit with iDrive 4: NBT Evo ID4 {VERSION} by Kordoff @ Cars Done (Android Auto and Apple CarPlay)");
    fits(nbt)?;
    let unit = look(nbt, files)?;
    println!("  software {}", unit.software);
    println!("  now on it: {}", if unit.there.is_empty() { "nothing of it yet" } else { &unit.there });
    if unit.same && !unit.crashed {
        println!("\nNBT Evo ID4 {VERSION} is already installed: nothing to do. Multimedia > Android Auto or Apple CarPlay > Open.");
        return Ok(false);
    }
    accept(&o.exe_dir, &unit.software, o.force)?;
    if !apple_chip(nbt)? {
        println!("  note    The Apple chip was not seen: Apple CarPlay needs it. Android Auto does not.");
    }
    for f in FOLDERS {
        if has(nbt, 'e', &format!("{PLUGINS}/{f}"))? && !has(nbt, 'e', &format!("{PLUGINS}/{f}/{MARKER}"))? {
            return Err(format!("NBT Evo ID4 was not installed: the folder {PLUGINS}/{f} is there already, but it is not from this project. Nothing was changed. \
                Take it off the way it was put on, then click Install again."));
        }
    }
    for dir in [PLUGINS.to_string(), format!("{PLUGINS}/NbtAad4"), format!("{PLUGINS}/NbtCarPlay4")] {
        if !has(nbt, 'd', &dir)? {
            nbt.run(&format!("mkdir {OMAP}{dir} && echo nbt-aad > {OMAP}{dir}/{MARKER}"), b"", true)?;
        }
    }
    // 1. every changed file next to the old one, read back. What was installed before is untouched until all are right
    let mut new = Vec::new();
    let copied = (|| -> R<()> {
        for (name, data) in files {
            let path = format!("{PLUGINS}/{name}");
            if get(nbt, &path)?.as_ref() == Some(data) {
                continue;
            }
            println!("  copy    {name}");
            new.push(*name);
            nbt.run_t(&format!("cat > {OMAP}{path}.new"), data, true, 180 + data.len() as u64 / 20_000)?;
            if get(nbt, &format!("{path}.new"))?.as_ref() != Some(data) {
                return Err(format!("Read back: the copy of {name} on the head unit is not right (storage full?). What was on it before is still there. Click Install again."));
            }
            omap(nbt, &format!("chmod {} {path}.new", if is_program(name) { "755" } else { "644" }))?;
        }
        Ok(())
    })();
    if let Err(e) = copied {
        for name in &new {
            let _ = nbt.run(&format!("rm -f {OMAP}{PLUGINS}/{name}.new"), b"", false);
        }
        return Err(e);
    }
    // 2. switched over by renaming: iDrive keeps the old library open, so it cannot be written over
    println!("  switch  {} new files, {} were there already", new.len(), files.len() - new.len());
    let half = |e: String| format!("{e}\nThe files were just being switched over: do NOT restart the head unit, click Install again.");
    for name in &new {
        omap(nbt, &format!("mv -f {PLUGINS}/{name}.new {PLUGINS}/{name}")).map_err(half)?;
    }
    // 3. all of them read once more
    for (name, data) in files {
        if is_program(name) {
            omap(nbt, &format!("chmod 755 {PLUGINS}/{name}")).map_err(half)?;
        }
        if get(nbt, &format!("{PLUGINS}/{name}")).map_err(half)?.as_ref() != Some(data) {
            return Err(format!("Read back: {name} on the head unit is not right. Do NOT restart the head unit, click Install again."));
        }
    }
    // an entry that once failed to start has switched itself off with these: now it gets a new try
    for f in FOLDERS {
        nbt.run(&format!("rm -f {OMAP}{PLUGINS}/{f}/loading {OMAP}{PLUGINS}/{f}/crashed"), b"", true).map_err(half)?;
    }
    nbt.run(&format!("cat > {OMAP}{PLUGINS}/NbtAad4/VERSION"), format!("{VERSION}\n").as_bytes(), true).map_err(half)?;
    println!("  ok      all {} files read back, the same as the official ones", files.len());
    println!("\nInstalled. After the restart: pair the phone with the car's Bluetooth, then Multimedia > Android Auto or Apple CarPlay > Open.");
    println!("Wireless needs the car's own Wi-Fi antenna. It stops after seconds? Set Connection to cable in the same menu.");
    Ok(true)
}

/// the author's own script on the head unit: (exit code, what it said)
fn aa_sh(nbt: &Nbt, word: &str, secs: u64) -> R<(i32, String)> {
    let (code, out) = nbt.run_t(&format!("{ON} sh {PLUGINS}/NbtAad4/aa.sh {word} 2>&1"), b"", false, secs)?;
    let out = String::from_utf8_lossy(&out).trim().to_string();
    out.lines().for_each(|l| println!("    {l}"));
    Ok((code, out))
}

/// true when something was removed
fn uninstall(nbt: &Nbt) -> R<bool> {
    let mut ours = Vec::new();
    for f in FOLDERS {
        if has(nbt, 'e', &format!("{PLUGINS}/{f}/{MARKER}"))? {
            ours.push(f);
        }
    }
    if ours.is_empty() {
        println!("NBT Evo ID4 is not installed: nothing to remove.");
        return Ok(false);
    }
    let hotspot = format!("{PLUGINS}/{HOTSPOT_COPY}");
    if has(nbt, 'e', &format!("{PLUGINS}/NbtAad4/aa.sh"))? {
        println!("  stop    Android Auto and Apple CarPlay");
        aa_sh(nbt, "stop-all", 300)?;
        if has(nbt, 'e', &hotspot)? {
            aa_sh(nbt, "restore", 120)?;
        }
    }
    if has(nbt, 'e', &hotspot)? {
        return Err("NBT Evo ID4 was not removed: the car's own hotspot settings could not be put back yet. Click Reboot head unit, wait until iDrive has started, then click Remove again.".into());
    }
    // first both .manifest files: without them iDrive ignores the folders, whatever happens to the rest
    for f in &ours {
        nbt.run(&format!("rm -f {OMAP}{PLUGINS}/{f}/{f}.manifest"), b"", true)?;
    }
    for f in &ours {
        nbt.run(&format!("{ON} rm -rf {PLUGINS}/{f}"), b"", false)?;
        if has(nbt, 'e', &format!("{PLUGINS}/{f}"))? {
            return Err(format!("NBT Evo ID4 was not removed: its menu entries are off, but the folder {f} is still in use. Click Reboot head unit, wait until iDrive has started, then click Remove again."));
        }
    }
    // the Plugins folder itself, when the install made it and nobody else uses it
    let left = nbt.read(&format!("ls -A {OMAP}{PLUGINS}"))?;
    if left.split_whitespace().eq([MARKER]) {
        nbt.run(&format!("{ON} rm -rf {PLUGINS}"), b"", false)?;
    }
    println!("NBT Evo ID4 removed. Its menu entries are gone after the next restart.");
    Ok(true)
}

/// The author's way: his aa.sh stops both programs, puts the car's hotspot settings back and asks BMW's own program for a
/// planned restart (it refuses while a software update runs)
fn restart(o: &Opts, nbt: &Nbt) -> R<()> {
    if !o.yes && ask("Restart the head unit now? The screen is dark for about a minute: no parking sensors, no camera. [Y/n] ").to_lowercase() == "n" {
        return Ok(());
    }
    if !has(nbt, 'e', &format!("{PLUGINS}/NbtAad4/aa.sh"))? {
        return Err("restart failed: this app restarts an NBT EVO with iDrive 4 only with NBT Evo ID4 on it".into());
    }
    let (code, out) = aa_sh(nbt, "stop-all", 300)?; // the long part first, so only the restart itself may cut the link
    if code != 0 {
        return Err(format!("restart failed: {}", out.lines().last().unwrap_or("the programs did not stop")));
    }
    match aa_sh(nbt, "reboot", 60) {
        Ok((0, out)) if out.contains("ecureset") && !out.contains("no reboot") => println!("The head unit is restarting; it is back in about a minute."),
        Err(e) if e.starts_with(LINK) => println!("The head unit is restarting (the screen did not go dark within 2 minutes? Turn the ignition off and on)."),
        Ok((_, out)) => return Err(format!("restart failed: {}", out.lines().last().unwrap_or("no reason given"))),
        Err(e) => return Err(e),
    }
    Ok(())
}

fn check(nbt: &Nbt, files: &Files) -> R<String> {
    let u = look(nbt, files)?;
    let fit = fits(nbt);
    let mut t = String::from("NBT EVO head unit with iDrive 4: what is installed (reads only)\n");
    t += &format!("  software: {}{}\n", u.software, if KNOWN.contains(&u.software.as_str()) { "" } else { " (nobody has reported NBT Evo ID4 on it yet)" });
    t += &format!("  NBT Evo ID4: {}\n", if u.there.is_empty() { "not installed" } else { &u.there });
    t += &format!("  Apple chip (for CarPlay): {}\n", if apple_chip(nbt)? { "seen" } else { "not seen" });
    let todo = if let Err(e) = fit {
        e
    } else if u.there.is_empty() {
        "NBT Evo ID4 is not installed: click Install on its row in the NBT EVO list.".into()
    } else if u.crashed {
        "A menu entry failed to start and switched itself off: click Install to give it a new try.".into()
    } else if !u.same {
        format!("Not all files are those of {VERSION}: click Install to put them right (its settings are kept).")
    } else {
        return Ok(t + "\nAll good. NBT Evo ID4 is installed: Multimedia > Android Auto or Apple CarPlay > Open.\n");
    };
    Ok(t + &format!("\nTo do:\n  - {todo}\n"))
}

/// the project's own logs in RAM (the author's installer takes the same names; the hotspot's password is in none of them)
fn is_log(n: &str) -> bool {
    n == "nbt-aad-state" || n.starts_with("nbt-") && (n.ends_with(".log") || n.ends_with(".state")) && n.chars().all(|c| c.is_ascii_alphanumeric() || "._-".contains(c))
}

fn save_logs(nbt: &Nbt, files: &Files) -> R<()> {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let target = std::env::current_dir().unwrap_or_default().join(format!("nbtevo-id4-logs-{secs}.zip"));
    let mut overview = check(nbt, files)?;
    for (title, cmd) in [("Settings", format!("cat {OMAP}{PLUGINS}/NbtAad4/settings 2>&1")), ("Files", format!("ls -l {OMAP}{PLUGINS}/NbtAad4 {OMAP}{PLUGINS}/NbtCarPlay4 2>&1")),
        ("System", "uname -a".into()), ("Programs", format!("{ON} pidin ar 2>&1"))] {
        overview += &format!("\n--- {title}\n{}", nbt.read(&cmd)?);
    }
    let mut zip = zip::ZipWriter::new(std::fs::File::create(&target).map_err(|e| format!("cannot write {}: {e}", target.display()))?);
    let mut add = |name: &str, data: &[u8]| -> R<()> {
        zip.start_file(name, zip::write::SimpleFileOptions::default()).map_err(|e| e.to_string())?;
        zip.write_all(&crate::privacy::scrub(data)).map_err(|e| e.to_string())
    };
    add("overview.txt", overview.as_bytes())?;
    let mut count = 1;
    for name in nbt.read(&format!("ls {OMAP}/dev/shmem"))?.split_whitespace().filter(|n| is_log(n)) {
        if let Some(d) = get(nbt, &format!("/dev/shmem/{name}"))? {
            add(name, &d)?;
            count += 1;
        }
    }
    zip.finish().map_err(|e| e.to_string())?;
    println!("{count} log files saved: {}\n{}", target.display(), crate::PRIVACY_NOTE);
    Ok(())
}

pub fn run(o: &Opts, nbt: &Nbt) -> R<()> {
    let package = || -> R<Files> {
        let path = official_package(&o.exe_dir, &PACKAGE)?;
        read_package(&std::fs::read(&path).map_err(|e| format!("cannot read {}: {e}", path.display()))?)
    };
    match o.action.as_str() {
        "install" => {
            if install(o, nbt, &package()?)? {
                if let Err(e) = restart(o, nbt) {
                    println!("\nNBT Evo ID4 is installed. Only the automatic restart did not work ({e}).");
                    println!("Restart it yourself: turn the ignition off, wait until the screen is dark, then on again.");
                }
            }
            Ok(())
        }
        // no restart here: the author's script that does it is gone with the rest
        "uninstall" => {
            if uninstall(nbt)? {
                println!("Restart it yourself: turn the ignition off, wait until the screen is dark, then on again.");
            }
            Ok(())
        }
        "check" => Ok(print!("{}", check(nbt, &package()?)?)),
        "logs" => save_logs(nbt, &package()?),
        "reboot" => restart(o, nbt),
        _ => Err("This fix is not for an NBT EVO with iDrive 4. Nothing was sent.".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn software_name() {
        assert_eq!(software("x\nversion=NBTevo_E16382A; rm\n"), "NBTevo_E16382A");
        assert_eq!(software("something else"), "unknown");
    }

    #[test]
    fn logs_never_take_the_hotspot_file() {
        assert!(is_log("nbt-aad-id4.log") && is_log("nbt-aad-nav.state") && is_log("nbt-aad-state"));
        assert!(!is_log("nbt-aad-id4-ap.cfg") && !is_log("nbt-aad-id4-ap.bak") && !is_log("nbt-x;y.log"));
    }

    #[test]
    fn manifests_are_switched_last() {
        assert!(FILES[11..].iter().all(|f| f.ends_with(".manifest")) && !FILES[..11].iter().any(|f| f.ends_with(".manifest")));
    }

    /// the real release, when it is on this PC (research copy)
    #[test]
    fn real_release_matches() {
        let p = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../research/nbtevo-id4").join(PACKAGE.file);
        let Ok(data) = std::fs::read(&p) else { return };
        assert_eq!(crate::sha256_hex(&data), PACKAGE.sha256);
        let f = read_package(&data).unwrap();
        assert!(f.len() == 13 && f[0].1.starts_with(b"\x7fELF") && read_package(&data[..5000]).is_err());
    }
}
