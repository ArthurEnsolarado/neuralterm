//! Lays out the logo and the information.

use crate::info::Info;

/// A slanted `$` followed by `>`.
const LOGO: [&str; 7] = [
    r"     __,--,_.___",
    r"    /       |\  \",
    r"   |   (----` \  \",
    r"    \   \      >  >",
    r".----)   |    /  /",
    r"|_    __/    /__/",
    r"  '--'",
];
const LOGO_WIDTH: usize = 19;
/// Columns before this one are the `$`, the rest is the `>`.
const LOGO_SPLIT: usize = 13;
const GAP: usize = 3;

pub struct Look {
    pub logo: bool,
    pub colors: bool,
    /// Columns of the console.
    pub width: usize,
}

/// One line, with its width counted without the color codes.
struct Line {
    text: String,
    width: usize,
}

impl Look {
    fn paint(&self, code: &str, text: &str) -> String {
        if self.colors && !text.is_empty() {
            format!("\x1b[{code}m{text}\x1b[0m")
        } else {
            text.to_owned()
        }
    }

    fn logo_line(&self, line: &str) -> Line {
        let split = line.len().min(LOGO_SPLIT);
        let (dollar, arrow) = line.split_at(split);
        Line {
            // Green `$`, white `>`, both bold to look thicker.
            text: self.paint("1;32", dollar) + &self.paint("1;97", arrow),
            width: line.len(),
        }
    }
}

fn clip(text: &str, width: usize) -> String {
    if text.chars().count() <= width {
        return text.to_owned();
    }
    let mut short: String = text.chars().take(width.saturating_sub(1)).collect();
    short.push('…');
    short
}

fn information(info: &Info, look: &Look, width: usize) -> Vec<Line> {
    let mut lines = Vec::new();
    let title = clip(&format!("{}@{}", info.user, info.host), width);
    let length = title.chars().count();
    lines.push(Line {
        text: look.paint("1;94", &title),
        width: length,
    });
    lines.push(Line {
        text: look.paint("90", &"─".repeat(length)),
        width: length,
    });

    for (field, value) in &info.fields {
        let label = field.label(info.language);
        let used = label.chars().count() + 2;
        let value = clip(value, width.saturating_sub(used));
        lines.push(Line {
            text: format!("{}: {value}", look.paint("1;34", label)),
            width: used + value.chars().count(),
        });
    }

    if look.colors {
        lines.push(Line {
            text: String::new(),
            width: 0,
        });
        for base in [30, 90] {
            let strip: String = (base..base + 8)
                .map(|code| look.paint(&code.to_string(), "███"))
                .collect();
            lines.push(Line {
                text: strip,
                width: 24,
            });
        }
    }
    lines
}

pub fn text(info: &Info, look: &Look) -> String {
    let beside = look.logo && look.width >= LOGO_WIDTH + GAP + 36;
    let room = if beside {
        look.width - LOGO_WIDTH - GAP - 1
    } else {
        look.width.saturating_sub(1)
    };
    let lines = information(info, look, room);

    let mut out = String::from("\n");
    if beside {
        // The logo sits next to the middle of the text.
        let top = lines.len().saturating_sub(LOGO.len()) / 3;
        for row in 0..lines.len().max(top + LOGO.len()) {
            let logo = row
                .checked_sub(top)
                .and_then(|index| LOGO.get(index))
                .map(|line| look.logo_line(line));
            let used = logo.as_ref().map_or(0, |line| line.width);
            if let Some(line) = logo {
                out.push_str(&line.text);
            }
            if let Some(line) = lines.get(row) {
                out.push_str(&" ".repeat(LOGO_WIDTH + GAP - used));
                out.push_str(&line.text);
            }
            out.push('\n');
        }
    } else {
        if look.logo && look.width > LOGO_WIDTH {
            for line in LOGO {
                out.push_str(&look.logo_line(line).text);
                out.push('\n');
            }
            out.push('\n');
        }
        for line in lines {
            out.push_str(&line.text);
            out.push('\n');
        }
    }
    out.push('\n');
    out
}

fn quote(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' | '\\' => {
                out.push('\\');
                out.push(c);
            }
            c if c.is_control() => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

pub fn json(info: &Info) -> String {
    let mut entries = vec![
        format!("  \"user\": {}", quote(&info.user)),
        format!("  \"host\": {}", quote(&info.host)),
    ];
    // A machine may have more than one graphics card: those become a list.
    let mut done = Vec::new();
    for (field, _) in &info.fields {
        if done.contains(field) {
            continue;
        }
        done.push(*field);
        let values: Vec<String> = info
            .fields
            .iter()
            .filter(|(other, _)| other == field)
            .map(|(_, value)| quote(value))
            .collect();
        let value = match values.as_slice() {
            [one] => one.clone(),
            many => format!("[{}]", many.join(", ")),
        };
        entries.push(format!("  \"{}\": {value}", field.key()));
    }
    format!("{{\n{}\n}}\n", entries.join(",\n"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::info::{Field, Language};

    fn plain(width: usize, logo: bool) -> String {
        let look = Look {
            logo,
            colors: false,
            width,
        };
        text(&Info::sample(Language::English), &look)
    }

    #[test]
    fn logo_beside_the_text_when_there_is_room() {
        let out = plain(100, true);
        assert!(out.lines().any(|l| l.contains("/  /") && l.contains(": ")));
        assert!(out.lines().all(|l| l.chars().count() < 100));
    }

    #[test]
    fn logo_above_the_text_in_a_narrow_window() {
        let out = plain(40, true);
        assert!(!out.lines().any(|l| l.contains("/  /") && l.contains(": ")));
        assert!(out.lines().all(|l| l.chars().count() < 40), "{out}");
    }

    #[test]
    fn without_logo() {
        assert!(!plain(100, false).contains("'--'"));
    }

    #[test]
    fn the_logo_fits_its_declared_width() {
        assert_eq!(LOGO.iter().map(|l| l.len()).max(), Some(LOGO_WIDTH));
        assert!(LOGO.iter().all(|l| l.is_ascii()));
    }

    #[test]
    fn json_escapes_and_groups() {
        let mut info = Info::sample(Language::English);
        info.user = "a\"b\\c".to_owned();
        info.fields.push((Field::Gpu, "Second".to_owned()));
        let out = json(&info);
        assert!(out.contains(r#""user": "a\"b\\c""#));
        assert!(out.contains(r#""gpu": ["Example Graphics", "Second"]"#));
    }
}
