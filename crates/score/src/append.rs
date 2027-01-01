use crate::{Error, parse};

pub(crate) const END: &str = "</svg>";

/// Checks that `after` is `before` with nothing changed and only marks added
/// at the end. Both must be valid painting files.
///
/// The file does not say which mode it was painted in, so this is a question
/// about two states of a file, not about one.
pub fn check_append_only(before: &str, after: &str) -> Result<(), Error> {
    parse(before)?;
    parse(after)?;
    let kept = before.trim_end().strip_suffix(END).unwrap_or(before);
    if after.starts_with(kept) {
        return Ok(());
    }
    let same = kept
        .bytes()
        .zip(after.bytes())
        .take_while(|(a, b)| a == b)
        .count();
    let line = 1 + kept.as_bytes()[..same]
        .iter()
        .filter(|&&b| b == b'\n')
        .count() as u32;
    Err(Error::NotAppended { line })
}
