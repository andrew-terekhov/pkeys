// SPDX-License-Identifier: AGPL-3.0-or-later
//! `pkeys enable` and `disable` on the files of a desktop that isn't running.

use std::path::Path;
use std::process::Command;

const RC: &str =
    "<labwc_config>\n  <onScreenKeyboard listener=\"omarchy-keyboard listen\" />\n  <keyboard/>\n</labwc_config>\n";
const AUTO: &str = "#!/bin/sh\n# Mine.\n. /usr/share/omarchy/default/labwc/autostart\nmine &\n";

fn pkeys(home: &Path, word: &str) -> bool {
    let mut c = Command::new(env!("CARGO_BIN_EXE_pkeys"));
    c.arg(word).env("HOME", home).env_remove("XDG_CONFIG_HOME").env_remove("LABWC_PID").env_remove("WAYLAND_DISPLAY");
    c.status().unwrap().success()
}

fn home(name: &str) -> std::path::PathBuf {
    let home = std::env::temp_dir().join(format!("pkeys-{name}-{}", std::process::id()));
    std::fs::create_dir_all(home.join(".config/labwc")).unwrap();
    home
}

#[test]
fn on_and_off_leaves_everything_as_it_was() {
    let home = home("on");
    let (rc, auto) = (home.join(".config/labwc/rc.xml"), home.join(".config/labwc/autostart"));
    let read = |p: &Path| std::fs::read_to_string(p).unwrap();
    // The files may be links to where someone keeps their settings.
    std::fs::write(home.join("real.xml"), RC).unwrap();
    std::os::unix::fs::symlink(home.join("real.xml"), &rc).unwrap();
    std::fs::write(&auto, AUTO).unwrap();
    assert!(pkeys(&home, "enable"));
    let (on, started) = (read(&rc), read(&auto));
    assert!(on.contains("pkeys listen'\" />"), "{on}");
    assert!(started.find("pkeys session").unwrap() < started.find(". /usr").unwrap(), "{started}");
    assert!(pkeys(&home, "enable"));
    assert_eq!((read(&rc), read(&auto)), (on, started), "twice is once");
    assert!(pkeys(&home, "disable"));
    assert_eq!((read(&rc).as_str(), read(&auto).as_str()), (RC, AUTO));
    assert!(rc.is_symlink());
    // What the scripts before 0.1 left.
    std::fs::write(&rc, RC.replace("omarchy-keyboard listen", "/home/a/pkeys/pkeys listen")).unwrap();
    std::fs::write(&auto, format!("/home/a/pkeys/desktop.sh & # pkeys\n{AUTO}")).unwrap();
    assert!(pkeys(&home, "enable"));
    assert_eq!(read(&auto).matches("# pkeys").count(), 1);
    assert!(pkeys(&home, "disable"));
    assert_eq!((read(&rc).as_str(), read(&auto).as_str()), (RC, AUTO));
    std::fs::remove_dir_all(home).unwrap();
}

#[test]
fn another_listener_is_left_alone() {
    let home = home("other");
    let rc = home.join(".config/labwc/rc.xml");
    let other = RC.replace("omarchy-keyboard listen", "mine");
    std::fs::write(&rc, &other).unwrap();
    assert!(!pkeys(&home, "enable"));
    assert!(pkeys(&home, "disable"));
    assert_eq!(std::fs::read_to_string(&rc).unwrap(), other);
    std::fs::remove_dir_all(home).unwrap();
}
