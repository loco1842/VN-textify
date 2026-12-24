//! Vietnamese Telex in two forms: [`transform`] converts text that is already typed, and
//! [`Composer`] converts a word while it is being typed, for an input method.

mod composer;
mod decode;
mod ffi;
mod letters;
mod syllable;
mod text;
mod words;

pub use composer::{Composer, Update};
pub use decode::Tones;
pub use text::transform;

/// Whether `word` decodes only while typing, where a second tone key corrects the first. Used by
/// scripts/build-english-words.mjs to find the English words that would suffer.
#[doc(hidden)]
pub fn decodes_only_while_typing(word: &str) -> bool {
    let keys: Vec<char> = word.chars().collect();
    let result = |stage| decode::decode(&keys, stage, Tones::Anywhere).map(|letters| decode::spell(&letters));
    result(decode::Stage::Text).is_none() && result(decode::Stage::Typed).is_some_and(|text| text != word)
}
