//! Finding the words the rules know in the names of controls and windows, in any language.

use crate::lists::*;

/// Lowercase, without hidden characters, with plain apostrophes, and with Arabic spelled one
/// way: people write the same word with and without its marks and hamzas.
pub(crate) fn norm(s: &str) -> String {
    wingmode_core::strip_format_chars(s)
        .trim()
        .to_lowercase()
        .chars()
        .filter(|c| !matches!(c, '\u{064B}'..='\u{0652}' | '\u{0670}' | '\u{0640}'))
        .map(|c| match c {
            '\u{2019}' | '\u{2018}' => '\'',
            'أ' | 'إ' | 'آ' | 'ٱ' => 'ا',
            'ى' => 'ي',
            'ة' => 'ه',
            c => c,
        })
        .collect()
}

/// What Arabic writes onto the front of a word: the article, "and", "with", "for".
const JOINED: &[&str] = &[
    "ال", "و", "ف", "ب", "ك", "ل", "لل", "وال", "بال", "فال", "كال", "ولل", "وبال", "وكال", "فبال",
    "فلل", "وب", "ول",
];

fn arabic(w: &str) -> bool {
    w.starts_with(|c| matches!(c, '\u{0621}'..='\u{064A}'))
}

/// Whether a word may start after `before`.
fn starts_word(before: &str, w: &str) -> bool {
    let start = before
        .char_indices()
        .rev()
        .find(|(_, c)| !c.is_alphanumeric())
        .map_or(0, |(i, c)| i + c.len_utf8());
    let joined = &before[start..];
    joined.is_empty() || (arabic(w) && JOINED.contains(&joined))
}

/// Scripts written without spaces: a word's end cannot be told from the next character.
fn unspaced(w: &str) -> bool {
    w.chars().any(|c| {
        matches!(c, '\u{3040}'..='\u{30FF}' | '\u{3400}'..='\u{9FFF}' | '\u{AC00}'..='\u{D7AF}')
    })
}

fn ends_word(rest: &str) -> bool {
    rest.chars().next().is_none_or(|c| !c.is_alphanumeric())
}

/// Whether `name` starts with one of `words` as a whole word or phrase, past any icon or
/// symbol in front of it.
pub(crate) fn names(name: &str, words: &[&'static str]) -> Option<&'static str> {
    let n = norm(name);
    let n = n.trim_start_matches(|c: char| !c.is_alphanumeric());
    words.iter().copied().find(|w| {
        n.strip_prefix(w)
            .or_else(|| n.strip_prefix("ال").filter(|_| arabic(w))?.strip_prefix(w))
            .is_some_and(|rest| unspaced(w) || ends_word(rest))
    })
}

/// Whether the whole of `name` is one of `words`.
pub(crate) fn is_exactly(name: &str, words: &[&'static str]) -> Option<&'static str> {
    let n = norm(name);
    let n = n.trim_matches(|c: char| !c.is_alphanumeric());
    words.iter().copied().find(|w| *w == n)
}

/// Whether `text` has one of `words` anywhere, as whole words; `delet*` matches the start of
/// a word.
pub(crate) fn mentions(text: &str, words: &[&'static str]) -> Option<&'static str> {
    let t = norm(text);
    words.iter().copied().find(|w| {
        let (stem, open) = match w.strip_suffix('*') {
            Some(s) => (s, true),
            None => (*w, false),
        };
        t.match_indices(stem).any(|(i, _)| {
            unspaced(stem)
                || (starts_word(&t[..i], stem) && (open || ends_word(&t[i + stem.len()..])))
        })
    })
}

pub(crate) fn denied_word(s: &str) -> Option<&'static str> {
    let s = norm(s);
    DENY_WORDS.iter().copied().find(|w| s.contains(w))
}

/// Whether a button called `name` ("OK", "Yes", "Next") says nothing about what it does, so
/// the words around it have to.
pub fn is_plain_answer(name: &str) -> bool {
    names(name, CONFIRM_WORDS).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arabic_is_read_however_it_is_spelled() {
        for name in ["حذف", "الحذف", "حَذْف", "حـذف", "\u{200F}حذف نهائي", "أحذف"]
        {
            assert!(names(name, DELETE_WORDS).is_some(), "{name}");
        }
        assert!(names("إزالة", DELETE_WORDS).is_some() && names("ازاله", DELETE_WORDS).is_some());
        assert!(names("محذوفات", DELETE_WORDS).is_none());
        assert!(mentions("سيتم الحذف وبالدفع", &["دفع"]).is_some());
        assert!(mentions("اندفع", &["دفع"]).is_none());
        // Other languages are matched as before.
        assert!(mentions("undelete", &["delete"]).is_none());
    }

    /// An Arabic word that is not written as `norm` leaves it would never match.
    #[test]
    fn arabic_words_are_listed_as_they_are_matched() {
        for list in [
            SEND_WORDS,
            PAY_WORDS,
            DELETE_WORDS,
            RUN_WORDS,
            SECRET_WORDS,
            AGREE_WORDS,
            CONFIRM_WORDS,
            DELETE_CONTEXT,
            PAY_CONTEXT,
            SEND_CONTEXT,
            RUN_CONTEXT,
            BIN_WORDS,
            SEARCH_STEMS,
            MESSAGE_STEMS,
            REPLY_WORDS,
            RUN_DIALOG_ASIDE,
            RUN_COMMAND_WORDS,
            ADDRESS_STEMS,
            GO_WORDS,
            OPEN_WORDS,
            PROGRAM_TYPES,
            SEND_INTENT,
            PAY_INTENT,
            DELETE_INTENT,
            RUN_INTENT,
            RUN_DIALOG_TITLES,
        ] {
            for w in list.iter().filter(|w| arabic(w)) {
                assert_eq!(norm(w), **w);
            }
        }
    }
}
