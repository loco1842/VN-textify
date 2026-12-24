use crate::decode::{Stage, decode, spell};
use crate::letters::{lower, tone_of_key};
use crate::syllable::is_onset;
use crate::text::{Evidence, Tally, is_listed, is_technical, judge_plain};
use crate::words::{CONTEXT, ENGLISH, WHILE_TYPING};

/// How much of the recent text to keep, for spotting URLs and paths.
const MAX_RECENT: usize = 256;

/// No word is this long, so the rest of it is passed straight on.
const MAX_WORD: usize = 32;

/// How many finished words to hold back while they may still turn out to be code.
const MAX_HELD: usize = 8;

/// Marks that join words ("và/hoặc") but also turn up in emails, paths and file names.
const JOINERS: [char; 4] = ['.', '-', '/', '+'];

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
    /// Finished words that the current one is joined to, as in "hoaf-nguyen@…". They aren't
    /// committed yet, because the rest may show that they are code.
    held: Vec<Held>,
    keys: Vec<char>,
    /// An apostrophe typed right after the keys. The next key tells whether it belongs to the word
    /// ("car's") or closes a quote ("'tất cả'").
    apostrophe: Option<char>,
    /// The text before the words being composed.
    recent: String,
    /// The language of the line so far. Unlike in finished text, nothing after the word is known
    /// yet, so a single word of evidence has to do.
    tally: Tally,
}

/// A finished word, the joiner after it and any digits after that.
struct Held {
    typed: String,
    shown: String,
    evidence: Evidence,
}

impl Composer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_composing(&self) -> bool {
        !self.keys.is_empty() || !self.held.is_empty()
    }

    /// The text as it should appear now.
    pub fn composing(&self) -> String {
        let mut text = self.held_text();
        match decode(&self.keys, Stage::Typing) {
            Some(letters) => text.push_str(&spell(&letters)),
            None => text.extend(&self.keys),
        }
        text.extend(self.apostrophe);
        text
    }

    /// Takes a typed character.
    pub fn type_char(&mut self, ch: char) -> Update {
        if ch.is_ascii_alphabetic() { self.type_letter(ch) } else { self.type_mark(ch) }
    }

    fn type_letter(&mut self, ch: char) -> Update {
        if self.apostrophe.is_some() {
            let commit = self.commit_word_as_typed(Evidence::Neither);
            return Update { commit, ..self.type_letter(ch) };
        }
        if self.keys.is_empty() {
            let is_contraction = !self.is_composing() && self.recent_ends_in_apostrophe();
            if is_contraction {
                self.tally.add(Evidence::English);
            }
            if is_contraction || self.is_code_with(ch) || (!self.is_composing() && self.recent_ends_in_word()) {
                let commit = self.commit_as_typed(Evidence::Neither);
                self.remember(ch.encode_utf8(&mut [0; 4]));
                return Update { commit, ..Update::default() };
            }
        }
        self.keys.push(ch);
        if self.keys.len() == MAX_WORD {
            return Update { commit: self.commit_word_as_typed(Evidence::Neither), handled: true, ..Update::default() };
        }
        self.show()
    }

    /// Takes anything but a plain letter. It ends the word, unless the word may go on after it.
    fn type_mark(&mut self, ch: char) -> Update {
        let commit = if self.is_composing() && self.is_code_with(ch) {
            self.commit_as_typed(Evidence::Neither)
        } else if self.can_wait() && matches!(ch, '\'' | '’') {
            self.apostrophe = Some(ch);
            return self.show();
        } else if self.can_wait() && JOINERS.contains(&ch) && self.held.len() < MAX_HELD {
            self.hold(ch);
            return self.show();
        } else if self.keys.is_empty()
            && let Some(last) = self.held.last_mut()
            && last.typed.len() < MAX_WORD
            && (ch.is_ascii_digit() || JOINERS.contains(&ch) && last.typed.ends_with(|end: char| end.is_ascii_digit()))
        {
            // "hoaf.1990" and "hoaf.100+123" may go on to be an email too.
            last.typed.push(ch);
            last.shown.push(ch);
            return self.show();
        } else {
            self.finish()
        };
        if ch.is_control() {
            // Return, keypad Enter, Tab and Shift-Tab lead to another line or field.
            self.reset();
        } else {
            self.remember(ch.encode_utf8(&mut [0; 4]));
        }
        Update { commit, ..Update::default() }
    }

    /// Whether there is a word that would be committed with marks it may have to lose again.
    fn can_wait(&self) -> bool {
        let typed: String = self.keys.iter().collect();
        !typed.is_empty() && self.apostrophe.is_none() && (!self.held.is_empty() || self.settle(&typed).0 != typed)
    }

    fn hold(&mut self, joiner: char) {
        let mut typed: String = self.keys.drain(..).collect();
        let (mut shown, evidence) = self.settle(&typed);
        typed.push(joiner);
        shown.push(joiner);
        self.held.push(Held { typed, shown, evidence });
    }

    /// Deletes the last letter shown, along with every key that shaped it.
    pub fn backspace(&mut self) -> Update {
        if !self.is_composing() {
            self.recent.pop();
            return Update::default();
        }
        if self.keys.is_empty() {
            // Deletes a digit or a joiner. Without any left, the word before them goes on.
            if let Some(mut last) = self.held.pop() {
                last.shown.pop();
                last.typed.pop();
                if last.typed.contains(JOINERS) {
                    self.held.push(last);
                } else {
                    self.keys.extend(last.typed.chars());
                }
            }
        } else if self.apostrophe.take().is_none() {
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

    /// Gives up on the current word and commits its keys as typed. Does nothing if they already
    /// show, or if the word has already ended.
    pub fn restore(&mut self) -> Update {
        let is_marked =
            decode(&self.keys, Stage::Typing).is_some_and(|word| !spell(&word).chars().eq(self.keys.iter().copied()));
        if !is_marked {
            return Update { commit: self.finish(), ..Update::default() };
        }
        Update { commit: self.commit_word_as_typed(Evidence::English), handled: true, ..Update::default() }
    }

    /// Ends the word and returns its final text.
    pub fn finish(&mut self) -> String {
        if self.keys.is_empty() {
            return self.commit(String::new(), Evidence::Neither);
        }
        let (word, evidence) = self.settle(&self.keys.iter().collect::<String>());
        self.commit(word, evidence)
    }

    /// Ends the current word as typed, whatever it decodes to.
    fn commit_word_as_typed(&mut self, evidence: Evidence) -> String {
        self.commit(self.keys.iter().collect(), evidence)
    }

    /// Ends the current word and those it is joined to, all as typed.
    fn commit_as_typed(&mut self, evidence: Evidence) -> String {
        let typed: String = self.held.drain(..).map(|held| held.typed).chain([self.keys.iter().collect()]).collect();
        self.commit(typed, evidence)
    }

    fn commit(&mut self, word: String, evidence: Evidence) -> String {
        let mut text = self.held_text();
        text.push_str(&word);
        text.extend(self.apostrophe.take());
        self.keys.clear();
        self.held.drain(..).for_each(|held| self.tally.add(held.evidence));
        self.tally.add(evidence);
        self.remember(&text);
        text
    }

    fn held_text(&self) -> String {
        self.held.iter().map(|held| held.shown.as_str()).collect()
    }

    /// Everything being composed, as it was typed.
    fn typed(&self) -> String {
        self.held
            .iter()
            .flat_map(|held| held.typed.chars())
            .chain(self.keys.iter().copied())
            .chain(self.apostrophe)
            .collect()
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

    /// Whether `ch` makes the text around the cursor a URL, a path or the like, or continues one.
    fn is_code_with(&self, ch: char) -> bool {
        let chunk = self.recent.rsplit(char::is_whitespace).next().unwrap_or_default();
        is_technical(&format!("{chunk}{}{ch}", self.typed()))
    }

    /// Whether the cursor follows letters that the next ones belong to: the word was given up with
    /// Escape, is too long, or lost the space after it. After a mere onset a rhyme can still be
    /// composed, as when "bna" is deleted back to "b" and retyped.
    fn recent_ends_in_word(&self) -> bool {
        let is_part = |ch: char| ch.is_alphabetic() || matches!(ch, '\'' | '’');
        let start = self.recent.trim_end_matches(is_part).len();
        let word: String = self.recent[start..].trim_start_matches(['\'', '’']).chars().map(lower).collect();
        !is_onset(&word)
    }

    /// Whether the cursor follows an apostrophe inside a word: "O'Hara".
    fn recent_ends_in_apostrophe(&self) -> bool {
        self.recent.strip_suffix(['\'', '’']).is_some_and(|before| before.ends_with(char::is_alphabetic))
    }

    fn remember(&mut self, text: &str) {
        self.recent.push_str(text);
        if self.recent.len() <= MAX_RECENT {
            return;
        }
        // Keep the last chunk whole, because any part of it can show that it is code.
        let chunk = self.recent.trim_end().rfind(char::is_whitespace).unwrap_or(0);
        self.recent.drain(..chunk);
        if self.recent.len() > MAX_RECENT {
            // It is too long by itself. A URL shows at its start, and the word at its end.
            let start = self.recent.floor_char_boundary(MAX_RECENT / 2);
            let end = self.recent.ceil_char_boundary(self.recent.len() - MAX_RECENT / 2);
            self.recent.drain(start..end);
        }
    }
}
