use ansistrip_core::{strip, strip_text};

#[test]
fn plain_text_is_unchanged() {
    let report = strip("plain log line\n");
    assert_eq!(report.clean, "plain log line\n");
    assert_eq!(report.total, 0);
}

#[test]
fn csi_colour_codes_are_removed() {
    let report = strip("\x1b[31merror\x1b[0m: disk");
    assert_eq!(report.clean, "error: disk");
    assert_eq!(report.count("csi"), 2);
    assert_eq!(report.total, 2);
}

#[test]
fn osc_title_is_removed() {
    let report = strip("\x1b]0;build\x07done");
    assert_eq!(report.clean, "done");
    assert_eq!(report.count("osc"), 1);
}

#[test]
fn unicode_survives_stripping() {
    let report = strip("héllo \x1b[1mworld\x1b[0m");
    assert_eq!(report.clean, "héllo world");
    assert_eq!(report.total, 2);
}

#[test]
fn helper_returns_clean_text_only() {
    assert_eq!(strip_text("a\x1b[0mb"), "ab");
}
