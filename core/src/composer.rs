use crate::decode::{Letter, Stage, Tones, decode, spell};
use crate::letters::{lower, tone_of_key};
use crate::syllable::is_onset;
use crate::text::{Evidence, Tally, is_listed, is_technical, judge_plain};
use crate::words::{CONTEXT, ENGLISH, WHILE_TYPING};

/// How much of the recent text to keep, for spotting URLs and paths.
const MAX_RECENT: usize = 256;

/// No word is this long, so the rest of it is passed straight on.
const MAX_WORD: usize = 32;

/// How many finished words to hold back while they may still turn out to be code. The part of an
/// email before the "@" has at most 64 characters, so it can't have more.
const MAX_HELD: usize = 32;

/// Marks that join words ("và/hoặc") but also turn up in URLs, emails, paths and file names.
const JOINERS: [char; 5] = ['.', '-', '/', '+', ':'];

/// English words that are everyday Vietnamese syllables too. While typing, one word is enough to make
/// a line English, so these say nothing: "do car hai" is do cả hai.
const ALSO_VIETNAMESE: [&str; 17] =
    ["an", "be", "can", "do", "go", "him", "i", "in", "long", "me", "my", "no", "so", "than", "them", "then", "to"];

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
/// By default the word always reads as Vietnamese while it is typed. When it ends, it goes back to
/// the keys if it isn't a Vietnamese syllable, or is an English word. With `set_shows_final`, it
/// shows at every key what it would end as.
#[derive(Default)]
pub struct Composer {
    /// Finished words that the current one is joined to, as in "hoaf-nguyen@…". They aren't
    /// committed yet, because the rest may show that they are code.
    held: Vec<Held>,
    keys: Vec<char>,
    /// Whether a letter was deleted from a word with marks. The next one takes its place, so in
    /// "ruts", Backspace, "t" the tone key may come before the "t".
    is_edited: bool,
    /// Whether that letter was the last thing to change. Until another is typed, what is left isn't
    /// taken for an English word: "hát" becomes "há", not "has".
    just_deleted: bool,
    /// An apostrophe typed right after the keys. The next key tells whether it belongs to the word
    /// ("car's") or closes a quote ("'tất cả'").
    apostrophe: Option<char>,
    /// Whether a space was typed after the word. Backspace takes it back and the word goes on: "gi",
    /// space, Backspace, "f" is gì. A second space asks for the English word if English also uses the
    /// spelling, such as "theme" for thêm. Any other key ends the word.
    has_space: bool,
    /// Whether the space after the word was taken back. The word already showed its final text, so
    /// it goes on doing that: "see" must not turn into "sê".
    is_reopened: bool,
    /// The text before the words being composed.
    recent: String,
    /// The language of the line so far. Unlike in finished text, nothing after the word is known
    /// yet, so a single word of evidence has to do.
    tally: Tally,
    /// The words in `recent` that `tally` counts, and where each one ends there. Deleting into a
    /// word takes its evidence back.
    counted: Vec<(usize, Evidence)>,
    tones: Tones,
    /// Whether to show each word as it would end now, instead of always as Vietnamese.
    shows_final: bool,
}

/// A finished word, the joiner after it and any digits and joiners after that.
struct Held {
    typed: String,
    shown: String,
    evidence: Evidence,
    /// `is_edited` and `just_deleted` of the word, for when the joiner is deleted again.
    is_edited: bool,
    just_deleted: bool,
}

impl Composer {
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets where tone keys count, from now on.
    pub fn set_tones(&mut self, tones: Tones) {
        self.tones = tones;
    }

    /// Sets whether the text shown is always what `finish` would return: "see" instead of "sê".
    /// For apps that may take the text at any key without telling.
    pub fn set_shows_final(&mut self, shows_final: bool) {
        self.shows_final = shows_final;
    }

    pub fn is_composing(&self) -> bool {
        !self.keys.is_empty() || !self.held.is_empty()
    }

    /// The text as it should appear now.
    pub fn composing(&self) -> String {
        let mut text = self.held_text();
        match self.decode(&self.keys, Stage::Typing) {
            _ if self.is_shown_final() => text.push_str(&self.settle(&self.keys.iter().collect::<String>()).0),
            Some(letters) => text.push_str(&spell(&letters)),
            None => text.extend(&self.keys),
        }
        text.extend(self.apostrophe);
        text.extend(self.has_space.then_some(' '));
        text
    }

    /// Takes a typed character.
    pub fn type_char(&mut self, ch: char) -> Update {
        if self.has_space {
            if ch == ' ' && self.is_ambiguous() {
                // One English word says nothing about the rest of the line.
                let commit = self.commit_word_as_typed(Evidence::Neither);
                return Update { commit, handled: true, ..Update::default() };
            }
            let settled = self.finish();
            let update = self.type_char(ch);
            return Update { commit: settled + &update.commit, ..update };
        }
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
                self.count(self.recent.len(), Evidence::English);
            }
            if is_contraction || self.is_code_with(ch) || (!self.is_composing() && self.recent_ends_in_word()) {
                let commit = self.commit_as_typed(Evidence::Neither);
                self.remember(ch.encode_utf8(&mut [0; 4]));
                return Update { commit, ..Update::default() };
            }
        }
        self.keys.push(ch);
        self.just_deleted = false;
        if self.keys.len() == MAX_WORD {
            return Update { commit: self.commit_word_as_typed(Evidence::Neither), handled: true, ..Update::default() };
        }
        self.show()
    }

    /// Takes anything but a plain letter. It ends the word, unless the word may go on after it.
    fn type_mark(&mut self, ch: char) -> Update {
        let commit = if self.is_composing() && self.is_code_with(ch) {
            self.commit_as_typed(Evidence::Neither)
        } else if ch == ' ' && !self.keys.is_empty() && self.apostrophe.is_none() {
            self.has_space = true;
            return self.show();
        } else if self.can_wait() && matches!(ch, '\'' | '’') {
            self.apostrophe = Some(ch);
            return self.show();
        } else if self.can_wait() && JOINERS.contains(&ch) && self.held.len() < MAX_HELD {
            self.hold(ch);
            return self.show();
        } else if self.keys.is_empty()
            && let Some(last) = self.held.last_mut()
            && last.typed.len() < MAX_WORD
            && (ch.is_ascii_digit() || JOINERS.contains(&ch))
        {
            // "hoaf.1990", "hoaf.100+123" and "hoaf--" may go on to be an email too.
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

    /// Whether the word is about to become Vietnamese, but English uses its spelling too.
    fn is_ambiguous(&self) -> bool {
        let typed: String = self.keys.iter().collect();
        self.apostrophe.is_none() && self.is_spelled(CONTEXT, &self.keys) && self.settle(&typed).0 != typed
    }

    fn hold(&mut self, joiner: char) {
        let mut typed: String = self.keys.drain(..).collect();
        let (mut shown, evidence) = self.settle(&typed);
        typed.push(joiner);
        shown.push(joiner);
        let (is_edited, just_deleted) = (self.is_edited, self.just_deleted);
        self.held.push(Held { typed, shown, evidence, is_edited, just_deleted });
        self.forget_edits();
    }

    /// Deletes the last letter shown, along with every key that shaped it.
    pub fn backspace(&mut self) -> Update {
        if !self.is_composing() {
            self.recent.pop();
            while let Some((_, evidence)) = self.counted.pop_if(|(end, _)| *end > self.recent.len()) {
                self.tally.remove(evidence);
            }
            return Update::default();
        }
        if std::mem::take(&mut self.has_space) {
            self.is_reopened = true;
            return self.show();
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
                    // As if the joiner had never been typed, except that the word shows as it did before it.
                    self.is_edited = last.is_edited;
                    self.just_deleted = last.just_deleted;
                    self.is_reopened = true;
                }
            }
        } else if self.apostrophe.take().is_none() {
            // A word shown as typed loses one key, so "see" becomes "se" and not "s".
            let is_shown_as_typed = self.is_shown_final() && !self.shows_marks();
            let letters = if is_shown_as_typed {
                None
            } else if self.is_shown_final() {
                self.decode_final(&self.keys)
            } else {
                self.decode(&self.keys, Stage::Typing)
            };
            match letters.and_then(|mut letters| letters.pop()) {
                Some(letter) => {
                    self.remove_keys(&letter.keys);
                    self.is_edited = true;
                    self.just_deleted = true;
                }
                None => _ = self.keys.pop(),
            }
            self.is_edited &= self.shows_marks();
            if self.keys.is_empty() {
                self.forget_edits();
            }
        }
        self.show()
    }

    /// Forgets how the current word was edited, because the next letter starts another.
    fn forget_edits(&mut self) {
        self.is_edited = false;
        self.just_deleted = false;
        self.is_reopened = false;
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

    /// Gives up on the last word that shows marks and commits its keys as typed. Does nothing if
    /// no word being composed shows any. One such word says nothing about the rest of the line.
    pub fn restore(&mut self) -> Update {
        if self.shows_marks() {
            return Update { commit: self.commit_word_as_typed(Evidence::Neither), handled: true, ..Update::default() };
        }
        let marked = self.held.iter_mut().rfind(|held| held.shown != held.typed);
        let handled = marked.is_some();
        if let Some(held) = marked {
            held.shown.clone_from(&held.typed);
            held.evidence = Evidence::Neither;
        }
        Update { commit: self.finish(), handled, ..Update::default() }
    }

    /// Whether the current word shows as it would end now.
    fn is_shown_final(&self) -> bool {
        self.shows_final || self.has_space || self.is_reopened
    }

    /// Whether the current word looks different from its keys.
    fn shows_marks(&self) -> bool {
        if self.is_shown_final() {
            let typed: String = self.keys.iter().collect();
            return self.settle(&typed).0 != typed;
        }
        self.decode(&self.keys, Stage::Typing).is_some_and(|word| !spell(&word).chars().eq(self.keys.iter().copied()))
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
        let mut text = String::new();
        for held in std::mem::take(&mut self.held) {
            text.push_str(&held.shown);
            // The joiner after the word isn't part of it.
            self.count(self.recent.len() + text.trim_end_matches(|ch: char| !ch.is_alphabetic()).len(), held.evidence);
        }
        text.push_str(&word);
        self.count(self.recent.len() + text.len(), evidence);
        text.extend(self.apostrophe.take());
        text.extend(std::mem::take(&mut self.has_space).then_some(' '));
        self.keys.clear();
        self.forget_edits();
        self.remember(&text);
        text
    }

    /// Counts what the word that ends at `end` in `recent` says about the line.
    fn count(&mut self, end: usize, evidence: Evidence) {
        if evidence != Evidence::Neither {
            self.tally.add(evidence);
            self.counted.push((end, evidence));
        }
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
        *self = Self { tones: self.tones, shows_final: self.shows_final, ..Self::default() };
    }

    /// The consonants before the word being composed that belong to it but are already in the text,
    /// as when "co " is deleted back to "c".
    fn onset(&self) -> &str {
        let word = if self.held.is_empty() { self.recent_word() } else { "" };
        if is_onset(&word.to_lowercase()) { word } else { "" }
    }

    /// The keys of the onset, then `keys`.
    fn with_onset(&self, keys: &[char]) -> Vec<char> {
        let onset = self.onset().chars().flat_map(|ch| match ch {
            'đ' => ['d'; 2].into_iter().take(2),
            'Đ' => ['D'; 2].into_iter().take(2),
            _ => [ch; 2].into_iter().take(1),
        });
        onset.chain(keys.iter().copied()).collect()
    }

    /// Decodes `keys` along with the onset before them, and returns only the letters after it.
    /// That is `None` too when the keys would change the onset, which can't be done any more.
    fn decode(&self, keys: &[char], stage: Stage) -> Option<Vec<Letter>> {
        let all = self.with_onset(keys);
        let before = all.len() - keys.len();
        let tones = if self.is_edited { Tones::Anywhere } else { self.tones };
        let mut letters = decode(&all, stage, tones)?;
        let onset = self.onset();
        let size = onset.chars().count();
        if letters.len() < size || !letters[..size].iter().map(|letter| letter.ch).eq(onset.chars()) {
            return None;
        }
        let mut rest = letters.split_off(size);
        rest.iter_mut().flat_map(|letter| &mut letter.keys).for_each(|key| *key -= before);
        Some(rest)
    }

    /// Decodes the keys as the word would end now. That must not depend on how the word is shown.
    fn decode_final(&self, keys: &[char]) -> Option<Vec<Letter>> {
        // What is left right after a deletion keeps its marks even if it is unfinished: "muốn" becomes
        // "muố". Once another letter is typed, it has to be a syllable again: "kêo" to "keep".
        let keeps_marks = self.is_edited && self.just_deleted;
        let unfinished = if keeps_marks { self.decode(keys, Stage::Typing) } else { None };
        unfinished.or_else(|| self.decode(keys, Stage::Typed))
    }

    /// The final text of the word with these keys, and what it says about the line.
    fn settle(&self, typed: &str) -> (String, Evidence) {
        let keys: Vec<char> = typed.chars().collect();
        let key: String = self.with_onset(&keys).into_iter().map(lower).collect();
        let may_be_english = !(self.is_edited && self.just_deleted);
        if may_be_english && (self.is_spelled(ENGLISH, &keys) || self.is_spelled(WHILE_TYPING, &keys)) {
            return (typed.to_owned(), Evidence::English);
        }
        let decoded = self.decode_final(&keys).map(|letters| spell(&letters)).filter(|result| result != typed);
        let is_ambiguous = may_be_english && self.is_spelled(CONTEXT, &keys);
        match decoded {
            None if ALSO_VIETNAMESE.contains(&key.as_str()) => (typed.to_owned(), Evidence::Neither),
            None => (typed.to_owned(), judge_plain(&key)),
            Some(_) if is_ambiguous && (self.tally.is_english(1) || self.follows_english_in_path()) => {
                (typed.to_owned(), Evidence::Neither)
            }
            Some(result) if is_ambiguous => (result, Evidence::Neither),
            Some(result) => (result, Evidence::Vietnamese),
        }
    }

    /// Whether the keys are a word on `list`. After a deletion they may only happen to spell one:
    /// "ruts" with its "t" retyped has the keys of "rust", but still means rút.
    fn is_spelled(&self, list: &[&str], keys: &[char]) -> bool {
        let all = self.with_onset(keys);
        let key: String = all.iter().copied().map(lower).collect();
        is_listed(list, &key) && (!self.is_edited || decode(&all, Stage::Typed, self.tones).is_some())
    }

    /// Whether a slash joins the word to an English one, as in the path "src/max".
    fn follows_english_in_path(&self) -> bool {
        if let Some(last) = self.held.last() {
            return last.typed.ends_with('/') && last.evidence == Evidence::English;
        }
        self.recent.ends_with('/') && self.counted.last() == Some(&(self.recent.len() - 1, Evidence::English))
    }

    /// Whether `ch` makes the text around the cursor a URL, a path or the like, or continues one.
    /// A backtick alone doesn't: what follows it may well be Vietnamese.
    fn is_code_with(&self, ch: char) -> bool {
        let chunk = self.recent.rsplit(char::is_whitespace).next().unwrap_or_default();
        is_technical(&format!("{chunk}{}{ch}", self.typed()).replace('`', ""))
    }

    /// Whether the cursor follows letters that the next ones belong to: the word was given up with
    /// Escape, is too long, or lost the space after it. After a mere onset a rhyme can still be
    /// composed, as when "bna" is deleted back to "b" and retyped.
    fn recent_ends_in_word(&self) -> bool {
        !is_onset(&self.recent_word().to_lowercase())
    }

    /// The letters right before the word being composed. An apostrophe between them counts.
    fn recent_word(&self) -> &str {
        let is_part = |ch: char| ch.is_alphabetic() || matches!(ch, '\'' | '’');
        let start = self.recent.trim_end_matches(is_part).len();
        self.recent[start..].trim_start_matches(['\'', '’'])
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
        // Words that are no longer kept can't be deleted here, so they stay in the tally.
        self.counted.retain_mut(|(end, _)| {
            let is_kept = *end > chunk;
            *end = end.saturating_sub(chunk);
            is_kept
        });
        if self.recent.len() > MAX_RECENT {
            // It is too long by itself. A URL shows at its start, and the word at its end.
            let start = self.recent.floor_char_boundary(MAX_RECENT / 2);
            let end = self.recent.ceil_char_boundary(self.recent.len() - MAX_RECENT / 2);
            self.recent.drain(start..end);
            self.counted.clear();
        }
    }
}
