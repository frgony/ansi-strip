//! ANSI escape sequence stripping for log files.
//!
//! The scanner recognises the common CSI, OSC, string, charset, and two-byte
//! escape forms. Ordinary UTF-8 text is copied through unchanged.

use std::collections::HashMap;

/// Result of stripping one input string.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Report {
    /// Text with escape sequences removed.
    pub clean: String,
    /// Number of sequences found for each kind.
    pub counts: HashMap<&'static str, usize>,
    /// Total number of escape sequences found.
    pub total: usize,
}

impl Report {
    fn record(&mut self, kind: &'static str) {
        *self.counts.entry(kind).or_insert(0) += 1;
        self.total += 1;
    }

    /// Return the count for a sequence kind, or zero when it was not seen.
    pub fn count(&self, kind: &str) -> usize {
        self.counts.get(kind).copied().unwrap_or(0)
    }
}

/// Remove ANSI escape sequences from `input`.
pub fn strip(input: &str) -> Report {
    let bytes = input.as_bytes();
    let mut report = Report {
        clean: String::with_capacity(input.len()),
        ..Report::default()
    };
    let mut index = 0;

    while index < bytes.len() {
        if bytes[index] != 0x1b {
            let ch = input[index..].chars().next().expect("valid utf-8 boundary");
            report.clean.push(ch);
            index += ch.len_utf8();
            continue;
        }

        if index + 1 >= bytes.len() {
            report.record("lone_escape");
            index += 1;
            continue;
        }

        match bytes[index + 1] {
            b'[' => index = consume_csi(bytes, index, &mut report),
            b']' => index = consume_osc(bytes, index, &mut report),
            b'P' | b'X' | b'^' | b'_' => index = consume_string(bytes, index, &mut report),
            b'(' | b')' | b'*' | b'+' | b'-' | b'.' | b'/' => {
                index = consume_charset(bytes, index, &mut report)
            }
            _ => {
                report.record("escape");
                let after = index + 1;
                let ch = input[after..].chars().next().expect("valid utf-8 boundary");
                index = after + ch.len_utf8();
            }
        }
    }

    report
}

/// Strip sequences and return only the cleaned text.
pub fn strip_text(input: &str) -> String {
    strip(input).clean
}

fn consume_csi(bytes: &[u8], start: usize, report: &mut Report) -> usize {
    let mut index = start + 2;
    while index < bytes.len() && !(0x40..=0x7e).contains(&bytes[index]) {
        index += 1;
    }
    if index < bytes.len() {
        report.record("csi");
        index + 1
    } else {
        report.record("unterminated_csi");
        bytes.len()
    }
}

fn consume_osc(bytes: &[u8], start: usize, report: &mut Report) -> usize {
    let mut index = start + 2;
    while index < bytes.len() {
        if bytes[index] == 0x07 {
            report.record("osc");
            return index + 1;
        }
        if bytes[index] == 0x1b && index + 1 < bytes.len() && bytes[index + 1] == b'\\' {
            report.record("osc");
            return index + 2;
        }
        index += 1;
    }
    report.record("unterminated_osc");
    bytes.len()
}

fn consume_string(bytes: &[u8], start: usize, report: &mut Report) -> usize {
    let mut index = start + 2;
    while index < bytes.len() {
        if bytes[index] == 0x1b && index + 1 < bytes.len() && bytes[index + 1] == b'\\' {
            report.record("string");
            return index + 2;
        }
        index += 1;
    }
    report.record("unterminated_string");
    bytes.len()
}

fn consume_charset(bytes: &[u8], start: usize, report: &mut Report) -> usize {
    let designator = start + 2;
    if designator >= bytes.len() {
        report.record("unterminated_charset");
        return bytes.len();
    }
    let rest = std::str::from_utf8(&bytes[designator..]).expect("valid utf-8");
    let ch = rest.chars().next().expect("non-empty remainder");
    report.record("charset");
    designator + ch.len_utf8()
}
