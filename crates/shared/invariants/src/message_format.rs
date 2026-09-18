//! The subset of `java.text.MessageFormat` that callers use: `{0}` style arguments and
//! single-quote escaping.

/// A message pattern, alone or with arguments. Replaces upstream's overload pairs.
pub trait MessageSpec {
    fn render(&self) -> String;
}
impl MessageSpec for &str {
    fn render(&self) -> String {
        format_message(self, &[])
    }
}
impl MessageSpec for &String {
    fn render(&self) -> String {
        format_message(self, &[])
    }
}
impl MessageSpec for String {
    fn render(&self) -> String {
        format_message(self, &[])
    }
}
impl MessageSpec for (&str, &[&str]) {
    fn render(&self) -> String {
        format_message(self.0, self.1)
    }
}
impl<const N: usize> MessageSpec for (&str, [&str; N]) {
    fn render(&self) -> String {
        format_message(self.0, &self.1)
    }
}

/// Panics on a malformed argument index, where Java throws `IllegalArgumentException`.
pub fn format_message(pattern: &str, args: &[&str]) -> String {
    let mut out = String::with_capacity(pattern.len());
    let mut chars = pattern.chars().peekable();
    let mut quoted = false;
    while let Some(c) = chars.next() {
        match c {
            '\'' if chars.peek() == Some(&'\'') => {
                chars.next();
                out.push('\'');
            }
            '\'' => quoted = !quoted,
            '{' if !quoted => {
                let mut index = String::new();
                loop {
                    match chars.next() {
                        Some('}') => break,
                        Some(c) => index.push(c),
                        None => panic!("Unmatched braces in the pattern: {pattern}"),
                    }
                }
                let n: usize = index
                    .trim()
                    .parse()
                    .unwrap_or_else(|_| panic!("can't parse argument number: {index}"));
                match args.get(n) {
                    Some(arg) => out.push_str(arg),
                    None => out.push_str(&format!("{{{n}}}")),
                }
            }
            c => out.push(c),
        }
    }
    out
}

/// Expected values follow the `java.text.MessageFormat` documentation.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn substitutes_and_unquotes() {
        assert_eq!("b and a", format_message("{1} and {0}", &["a", "b"]));
        assert_eq!("{1}", format_message("{1}", &["a"]));
        assert_eq!("it's", format_message("it''s", &[]));
        assert_eq!("{0}", format_message("'{0}'", &["a"]));
        assert_eq!("dont", format_message("don't", &[]));
    }
}
