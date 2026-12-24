use crate::decode::{Stage, decode, spell};
use crate::letters::{lower, tone_of_key};
use crate::text::{Evidence, Tally, is_listed, is_technical, judge_plain};
use crate::words::{CONTEXT, ENGLISH, TWO_TONES};

/// The text since the last space is only needed to spot URLs and paths, so it can be cut short.
const MAX_CHUNK: usize = 256;

/// Halves of "didn't" and the like that decode as Vietnamese. Only an apostrophe gives them away.
const BEFORE_APOSTROPHE: &[&str] = &["didn", "doesn", "hasn", "isn"];

/// What the input method should do after a key.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Update {
    /// Text to insert for good, replacing the word being composed.
    pub commit: String,
    /// The word still being composed.
    pub composing: String,
    /// False when the app should also receive the key, after `commit` is inserted.
    pub handled: bool,
}

/// Composes one word at a time from the keys as they are typed.
///
/// The word always reads as Vietnamese while it is typed. When it ends, it goes back to the keys
/// if it isn't a Vietnamese syllable, or is an English word.
#[derive(Default)]
pub struct Composer {
    keys: Vec<char>,
    /// Text since the last space, up to the current word.
    chunk: String,
    /// The language of the line so far. Unlike in finished text, nothing after the word is known
    /// yet, so a single word of evidence has to do.
    tally: Tally,
}

impl Composer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_composing(&self) -> bool {
        !self.keys.is_empty()
    }

    /// The word as it should appear now.
    pub fn composing(&self) -> String {
        decode(&self.keys, Stage::Typing).map_or_else(|| self.keys.iter().collect(), |letters| spell(&letters))
    }

    /// Takes a typed character.
    pub fn type_char(&mut self, ch: char) -> Update {
        if ch.is_ascii_alphabetic() && (self.is_composing() || !is_technical(&format!("{}{ch}", self.chunk))) {
            self.keys.push(ch);
            return Update { composing: self.composing(), handled: true, ..Update::default() };
        }
        let typed: String = self.keys.iter().collect();
        let commit = if matches!(ch, '\'' | '’') && BEFORE_APOSTROPHE.contains(&typed.to_ascii_lowercase().as_str()) {
            self.commit_keys()
        } else {
            self.finish()
        };
        if ch.is_whitespace() {
            self.chunk.clear();
        } else {
            self.remember(&ch.to_string());
        }
        if matches!(ch, '\n' | '\r') {
            self.tally = Tally::default();
        }
        Update { commit, ..Update::default() }
    }

    /// Deletes the last letter shown, along with every key that shaped it.
    pub fn backspace(&mut self) -> Update {
        if !self.is_composing() {
            self.chunk.pop();
            return Update::default();
        }
        match decode(&self.keys, Stage::Typing).and_then(|mut letters| letters.pop()) {
            Some(letter) => self.remove_keys(&letter.keys),
            None => _ = self.keys.pop(),
        }
        Update { composing: self.composing(), handled: true, ..Update::default() }
    }

    fn remove_keys(&mut self, removed: &[usize]) {
        let mut kept: Vec<(usize, char)> = Vec::with_capacity(self.keys.len());
        for (at, &key) in self.keys.iter().enumerate().filter(|(at, _)| !removed.contains(at)) {
            // Two tone keys that only now touch would read as a doubled key.
            let is_echo = kept.last().is_some_and(|&(before, last)| before + 1 < at && last == key);
            if !(is_echo && tone_of_key(lower(key)).is_some()) {
                kept.push((at, key));
            }
        }
        self.keys = kept.into_iter().map(|(_, key)| key).collect();
    }

    /// Gives up on the word and commits the keys as typed. Does nothing if they already show.
    pub fn restore(&mut self) -> Update {
        let typed: String = self.keys.iter().collect();
        if typed == self.composing() {
            return Update { commit: self.finish(), ..Update::default() };
        }
        Update { commit: self.commit_keys(), handled: true, ..Update::default() }
    }

    /// Ends the word as English, whatever it decodes to.
    fn commit_keys(&mut self) -> String {
        let typed: String = std::mem::take(&mut self.keys).into_iter().collect();
        self.tally.add(Evidence::English);
        self.remember(&typed);
        typed
    }

    /// Ends the word and returns its final text.
    pub fn finish(&mut self) -> String {
        if !self.is_composing() {
            return String::new();
        }
        let typed: String = std::mem::take(&mut self.keys).into_iter().collect();
        let (result, evidence) = self.settle(&typed);
        self.tally.add(evidence);
        self.remember(&result);
        result
    }

    /// Forgets everything, for when the cursor moves somewhere else.
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    fn settle(&self, typed: &str) -> (String, Evidence) {
        let key = typed.to_ascii_lowercase();
        if is_listed(ENGLISH, &key) || is_listed(TWO_TONES, &key) {
            return (typed.to_owned(), Evidence::English);
        }
        let keys: Vec<char> = typed.chars().collect();
        let decoded = decode(&keys, Stage::Typed).map(|letters| spell(&letters)).filter(|result| result != typed);
        match decoded {
            None => (typed.to_owned(), judge_plain(&key)),
            Some(_) if is_listed(CONTEXT, &key) && self.tally.is_english(1) => (typed.to_owned(), Evidence::Neither),
            Some(result) if is_listed(CONTEXT, &key) => (result, Evidence::Neither),
            Some(result) => (result, Evidence::Vietnamese),
        }
    }

    fn remember(&mut self, text: &str) {
        if self.chunk.len() < MAX_CHUNK {
            self.chunk.push_str(text);
        }
    }
}
