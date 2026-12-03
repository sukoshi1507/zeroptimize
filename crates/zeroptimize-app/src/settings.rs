//! The language chosen with F2, kept from one launch to the next.

use std::path::{Path, PathBuf};

use zeroptimize_ui::i18n::Lang;

/// `$XDG_CONFIG_HOME/zeroptimize/lang`, or the same under `~/.config`.
pub fn lang_file() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
    Some(base.join("zeroptimize/lang"))
}

pub fn load_lang(path: &Path) -> Option<Lang> {
    let text = std::fs::read_to_string(path).ok()?;
    [Lang::Fr, Lang::En, Lang::Ja, Lang::Zh].into_iter().find(|l| l.code() == text.trim())
}

pub fn save_lang(path: &Path, lang: Lang) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(path, lang.code())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_language_is_kept_and_anything_else_is_ignored() {
        let dir = std::env::temp_dir().join(format!("zeroptimize-lang-{}", std::process::id()));
        let path = dir.join("sub/lang");
        assert_eq!(load_lang(&path), None);
        for lang in [Lang::En, Lang::Ja, Lang::Zh, Lang::Fr] {
            save_lang(&path, lang).unwrap();
            assert_eq!(load_lang(&path), Some(lang));
        }
        std::fs::write(&path, "xx").unwrap();
        assert_eq!(load_lang(&path), None);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
