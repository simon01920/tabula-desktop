// SPDX-License-Identifier: MIT OR Apache-2.0
//! The canonical writer and its indented variant.

use super::Json;

pub(super) fn write(value: &Json, pretty: bool) -> String {
    let mut writer = Writer {
        out: String::with_capacity(1024),
        pretty,
    };
    writer.value(value, 0);
    writer.out
}

struct Writer {
    out: String,
    pretty: bool,
}

impl Writer {
    fn value(&mut self, value: &Json, depth: usize) {
        match value {
            Json::Null => self.out.push_str("null"),
            Json::Bool(flag) => self.out.push_str(if *flag { "true" } else { "false" }),
            Json::Int(number) => self.out.push_str(&number.to_string()),
            Json::Number(number) => self.out.push_str(number.as_str()),
            Json::String(text) => self.string(text),
            Json::Array(items) => self.container('[', ']', depth, items, |writer, item| {
                writer.value(item, depth + 1)
            }),
            Json::Object(members) => {
                self.container('{', '}', depth, members.iter(), |writer, (key, member)| {
                    writer.string(key);
                    writer.out.push_str(if writer.pretty { " : " } else { ":" });
                    writer.value(member, depth + 1);
                })
            }
        }
    }

    fn container<I: IntoIterator>(
        &mut self,
        open: char,
        close: char,
        depth: usize,
        items: I,
        item: impl Fn(&mut Self, I::Item),
    ) {
        self.out.push(open);
        let mut empty = true;
        for element in items {
            if !empty {
                self.out.push(',');
            }
            empty = false;
            self.line(depth + 1);
            item(self, element);
        }
        // Empty containers hold an empty line in the mobile format.
        if empty && self.pretty {
            self.out.push('\n');
        }
        self.line(depth);
        self.out.push(close);
    }

    fn line(&mut self, depth: usize) {
        if self.pretty {
            self.out.push('\n');
            self.out.extend(std::iter::repeat_n("  ", depth));
        }
    }

    fn string(&mut self, text: &str) {
        self.out.push('"');
        for character in text.chars() {
            match character {
                '"' => self.out.push_str("\\\""),
                '\\' => self.out.push_str("\\\\"),
                '\u{8}' => self.out.push_str("\\b"),
                '\u{c}' => self.out.push_str("\\f"),
                '\n' => self.out.push_str("\\n"),
                '\r' => self.out.push_str("\\r"),
                '\t' => self.out.push_str("\\t"),
                control if control < ' ' => {
                    self.out.push_str(&format!("\\u{:04x}", u32::from(control)))
                }
                other => self.out.push(other),
            }
        }
        self.out.push('"');
    }
}
