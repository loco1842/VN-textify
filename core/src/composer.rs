use crate::decode::{Stage, decode, spell};
use crate::letters::{lower, tone_of_key};
use crate::text::{Evidence, Tally, is_listed, is_technical, judge_plain};
use crate::words::{CONTEXT, ENGLISH, WHILE_TYPING};

/// How much of the recent text to keep, for spotting URLs and paths.
const MAX_RECENT: usize = 256;

/// No word is this long, so the rest of it is passed straight on.
const MAX_WORD: usize = 32;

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
    /// An apostrophe typed right after the keys. The next key tells whether it belongs to the word
    /// ("car's") or closes a quote ("'tất cả'").
    apostrophe: Option<char>,
    /// Whether the cursor is inside a run of letters too long to be a word.
    is_endless: bool,
    /// The text before the current word.
    recent: String,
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
        let mut word =
            decode(&self.keys, Stage::Typing).map_or_else(|| self.keys.iter().collect(), |word| spell(&word));
        word.extend(self.apostrophe);
        word
    }

    /// Takes a typed character.
    pub fn type_char(&mut self, ch: char) -> Update {
        if self.apostrophe.is_some() && ch.is_ascii_alphabetic() {
            let commit = self.commit_keys(Evidence::English);
            let next = self.type_char(ch);
            return Update { commit: commit + &next.commit, ..next };
        }
        if ch.is_ascii_alphabetic() {
            if self.is_endless || (!self.is_composing() && self.is_in_code(&ch.to_string())) {
                self.remember(&ch.to_string());
                return Update::default();
            }
            self.keys.push(ch);
            if self.keys.len() == MAX_WORD {
                self.is_endless = true;
                return Update { commit: self.commit_keys(Evidence::English), handled: true, ..Update::default() };
            }
            return self.show();
        }
        self.is_endless = false;
        let typed = self.typed();
        if matches!(ch, '\'' | '’') && self.apostrophe.is_none() && self.settle(&typed).0 != typed {
            self.apostrophe = Some(ch);
            return self.show();
        }
        let is_code = self.is_composing() && self.is_in_code(&format!("{typed}{ch}"));
        let commit = if is_code { self.commit_keys(Evidence::Neither) } else { self.finish() };
        if ch.is_control() {
            // Return, keypad Enter, Tab and Shift-Tab lead to another line or field.
            self.reset();
        } else {
            self.remember(&ch.to_string());
        }
        Update { commit, ..Update::default() }
    }

    /// Deletes the last letter shown, along with every key that shaped it.
    pub fn backspace(&mut self) -> Update {
        if !self.is_composing() {
            self.recent.pop();
            return Update::default();
        }
        if self.apostrophe.take().is_none() {
            match decode(&self.keys, Stage::Typing).and_then(|mut letters| letters.pop()) {
                Some(letter) => self.remove_keys(&letter.keys),
                None => _ = self.keys.pop(),
            }
        }
        self.show()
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
        if self.typed() == self.composing() {
            return Update { commit: self.finish(), ..Update::default() };
        }
        Update { commit: self.commit_keys(Evidence::English), handled: true, ..Update::default() }
    }

    /// Ends the word and returns its final text.
    pub fn finish(&mut self) -> String {
        if !self.is_composing() {
            return String::new();
        }
        let (result, evidence) = self.settle(&self.keys.iter().collect::<String>());
        self.commit(result, evidence)
    }

    /// Ends the word as typed, whatever it decodes to.
    fn commit_keys(&mut self, evidence: Evidence) -> String {
        self.commit(self.keys.iter().collect(), evidence)
    }

    fn commit(&mut self, mut word: String, evidence: Evidence) -> String {
        word.extend(self.apostrophe.take());
        self.keys.clear();
        self.tally.add(evidence);
        self.remember(&word);
        word
    }

    /// The keys of the current word, as they were typed.
    fn typed(&self) -> String {
        self.keys.iter().chain(&self.apostrophe).collect()
    }

    fn show(&self) -> Update {
        Update { composing: self.composing(), handled: true, ..Update::default() }
    }

    /// Forgets everything, for when the cursor moves somewhere else.
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    fn settle(&self, typed: &str) -> (String, Evidence) {
        let key = typed.to_ascii_lowercase();
        if is_listed(ENGLISH, &key) || is_listed(WHILE_TYPING, &key) {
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

    /// Whether `next` continues a URL, a path or the like.
    fn is_in_code(&self, next: &str) -> bool {
        let chunk = self.recent.rsplit(char::is_whitespace).next().unwrap_or_default();
        is_technical(&format!("{chunk}{next}"))
    }

    /// Keeps the start of a long chunk rather than its end, because that is where a URL shows.
    fn remember(&mut self, text: &str) {
        if self.recent.len() < MAX_RECENT {
            self.recent.push_str(text);
        } else if text.ends_with(char::is_whitespace) {
            self.recent.clear();
        }
    }
}
