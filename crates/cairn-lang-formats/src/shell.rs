//! The arguments of a command line a message offers to paste.

use std::path::{MAIN_SEPARATOR, Path};

use cairn_lang_core::ids::shown_text;

/// `path` as one argument that the shell running `cairn` and then `cairn` itself read back as
/// `path`, or `None` when no spelling is or a message cannot show it as it is.
#[must_use]
pub fn shell_argument(path: &Path) -> Option<String> {
    let text = path.to_str().filter(|text| shown_text(text) == *text)?;
    // A leading `-` would make the argument a flag.
    let here = text
        .starts_with('-')
        .then(|| format!(".{MAIN_SEPARATOR}{text}"));
    shell_word(here.as_deref().unwrap_or(text), cfg!(windows))
}

/// `text` as one shell word: bare when every character is one no shell reads, otherwise in POSIX
/// single quotes, or on Windows in the double quotes PowerShell and `cmd` share; `None` on Windows
/// when either of those does not read it back from them.
fn shell_word(text: &str, windows: bool) -> Option<String> {
    let plain = |c: char| c.is_alphanumeric() || matches!(c, '/' | '.' | '_' | '-');
    if !windows {
        return Some(if !text.is_empty() && text.chars().all(plain) {
            text.to_owned()
        } else {
            format!("'{}'", text.replace('\'', r"'\''"))
        });
    }
    if !text.is_empty() && text.chars().all(|c| plain(c) || matches!(c, '\\' | ':')) {
        return Some(text.to_owned());
    }
    // Inside double quotes PowerShell expands `$` and escapes with a backtick, and ends them at a
    // curly double quote as at `"`; `cmd` expands `%`. Single quotes are no word to `cmd`.
    let read_inside = ['$', '`', '%', '"', '\u{201c}', '\u{201d}', '\u{201e}'];
    // From `cmd` and Windows PowerShell a program reads `\"` as a quote, and PowerShell 7 passes a
    // doubled `\` on as two.
    (!text.contains(read_inside) && !text.ends_with('\\')).then(|| format!("\"{text}\""))
}

#[cfg(test)]
mod tests;
