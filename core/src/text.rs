use std::collections::HashSet;

use crate::decode::{Stage, Tones, decode, spell};
use crate::letters::lower;
use crate::syllable::{Fit, has_stop_final, rhyme_of};
use crate::words::{CONTEXT, ENGLISH};

/// English words that are also toneless syllables, so their spelling alone says nothing.
const ENGLISH_FUNCTION_WORDS: &[&str] = &[
    "a", "an", "be", "by", "can", "do", "go", "him", "i", "in", "into", "long", "me", "my", "no", "on", "so", "than",
    "the", "them", "then", "to",
];

pub fn is_listed(list: &[&str], word: &str) -> bool {
    list.binary_search(&word).is_ok()
}

/// What a word says about the language around it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Evidence {
    English,
    Vietnamese,
    Neither,
}

/// Judges a word that didn't decode, from its lowercase spelling.
pub fn judge_plain(key: &str) -> Evidence {
    if ENGLISH_FUNCTION_WORDS.contains(&key) {
        return Evidence::English;
    }
    if key.chars().count() == 1 {
        return Evidence::Neither;
    }
    if !key.chars().all(|ch| ch.is_ascii_lowercase()) {
        return Evidence::Vietnamese;
    }
    match rhyme_of(key, Fit::Whole) {
        Some(rhyme) if !has_stop_final(rhyme) => Evidence::Neither,
        _ => Evidence::English,
    }
}

/// Counts the evidence in one line.
#[derive(Clone, Copy, Default)]
pub struct Tally {
    pub english: usize,
    pub total: usize,
}

impl Tally {
    pub fn add(&mut self, evidence: Evidence) {
        self.english += usize::from(evidence == Evidence::English);
        self.total += usize::from(evidence != Evidence::Neither);
    }

    /// Takes back what `add` counted.
    pub fn remove(&mut self, evidence: Evidence) {
        self.english -= usize::from(evidence == Evidence::English);
        self.total -= usize::from(evidence != Evidence::Neither);
    }

    /// More than 70% English, from at least `least` words.
    pub fn is_english(self, least: usize) -> bool {
        self.total >= least && self.english * 10 > self.total * 7
    }
}

/// URLs, emails, paths, file names, identifiers: anything a tone mark would break.
pub fn is_technical(chunk: &str) -> bool {
    if chunk.contains("://") || chunk.contains(['@', '_', '=', '\\', '`']) || chunk.matches('/').count() > 1 {
        return true;
    }
    if let Some(slash) = chunk.find('/')
        && slash <= 2
        && chunk[..slash].chars().all(|ch| matches!(ch, '~' | '.'))
    {
        return true;
    }
    let mut before = ['\0'; 2];
    let mut has_letter = false;
    chunk.chars().any(|ch| {
        // After a digit, the dot only shows a file name if there is a word before it: "anh-1990.jpg"
        // is one, but "1.Xin" starts a list.
        let is_dotted = before[0].is_alphabetic() || (before[0].is_ascii_digit() && has_letter);
        let joined = (is_dotted && before[1] == '.' && ch.is_alphabetic())
            || (before[1].is_alphabetic() && ch.is_ascii_digit())
            || (before[1].is_ascii_digit() && ch.is_alphabetic());
        before = [before[1], ch];
        has_letter |= ch.is_alphabetic();
        joined
    })
}

fn is_word_char(ch: char) -> bool {
    ch.is_alphabetic() || ('\u{300}'..='\u{36f}').contains(&ch)
}

/// Byte ranges of the words in a chunk. An apostrophe between letters is part of the word.
fn word_ranges(chunk: &str) -> Vec<(usize, usize)> {
    let mut ranges: Vec<(usize, usize)> = Vec::new();
    let mut start = None;
    let mut chars = chunk.char_indices().peekable();
    while let Some((at, ch)) = chars.next() {
        let continues = is_word_char(ch)
            || (start.is_some()
                && matches!(ch, '\'' | '’')
                && chars.peek().is_some_and(|&(_, next)| is_word_char(next)));
        if continues {
            start.get_or_insert(at);
        } else if let Some(from) = start.take() {
            ranges.push((from, at));
        }
    }
    ranges.extend(start.map(|from| (from, chunk.len())));
    ranges
}

struct Word<'a> {
    text: &'a str,
    start: usize,
    decoded: Option<String>,
    is_ambiguous: bool,
    evidence: Evidence,
}

fn read_word<'a>(text: &'a str, start: usize, skip: &HashSet<String>, tones: Tones) -> Word<'a> {
    let key: String = text.chars().map(lower).collect();
    let is_skipped = !skip.is_empty() && key.char_indices().any(|(at, ch)| skip.contains(&key[..at + ch.len_utf8()]));
    if text.contains(['\'', '’']) || is_listed(ENGLISH, &key) || is_skipped {
        return Word { text, start, decoded: None, is_ambiguous: false, evidence: Evidence::English };
    }
    let keys: Vec<char> = text.chars().take(16).collect();
    let decoded = decode(&keys, Stage::Text, tones).map(|letters| spell(&letters)).filter(|result| result != text);
    let is_ambiguous = decoded.is_some() && is_listed(CONTEXT, &key);
    let evidence = match decoded {
        _ if is_ambiguous => Evidence::Neither,
        Some(_) if !ENGLISH_FUNCTION_WORDS.contains(&key.as_str()) => Evidence::Vietnamese,
        _ => judge_plain(&key),
    };
    Word { text, start, decoded, is_ambiguous, evidence }
}

/// Whether the words on both sides of `words[at]` are English. Names are common in Vietnamese
/// text, so a capitalized neighbor proves nothing.
fn has_english_neighbors(words: &[Word], at: usize) -> bool {
    let is_english = |word: Option<&Word>| {
        word.is_some_and(|word| word.evidence == Evidence::English && !word.text.starts_with(char::is_uppercase))
    };
    at > 0 && is_english(words.get(at - 1)) && is_english(words.get(at + 1))
}

/// Whether a slash joins `words[at]` to an English word, as in the path "src/max".
fn is_in_english_path(line: &str, words: &[Word], at: usize) -> bool {
    let is_joined = |left: &Word, right: &Word| &line[left.start + left.text.len()..right.start] == "/";
    let word = &words[at];
    let before = at.checked_sub(1).map(|at| &words[at]);
    before.is_some_and(|before| before.evidence == Evidence::English && is_joined(before, word))
        || words.get(at + 1).is_some_and(|after| after.evidence == Evidence::English && is_joined(word, after))
}

/// Decodes one line. Words that are common in both languages follow the language around them.
fn transform_line(line: &str, skip: &HashSet<String>, tones: Tones, result: &mut String) {
    let mut words: Vec<Word> = Vec::new();
    for chunk in line.split_whitespace() {
        if is_technical(chunk) {
            continue;
        }
        let offset = chunk.as_ptr() as usize - line.as_ptr() as usize;
        words.extend(
            word_ranges(chunk)
                .into_iter()
                .map(|(start, end)| read_word(&chunk[start..end], offset + start, skip, tones)),
        );
    }
    let mut tally = Tally::default();
    words.iter().for_each(|word| tally.add(word.evidence));

    let mut end = 0;
    for (at, word) in words.iter().enumerate() {
        let Some(decoded) = &word.decoded else { continue };
        let is_english =
            || tally.is_english(3) || has_english_neighbors(&words, at) || is_in_english_path(line, &words, at);
        if word.is_ambiguous && is_english() {
            continue;
        }
        result.push_str(&line[end..word.start]);
        result.push_str(decoded);
        end = word.start + word.text.len();
    }
    result.push_str(&line[end..]);
}

/// Turns Telex typed as plain text into Vietnamese, leaving English words and code alone. Words
/// that start with one of `skip_words` are left alone too.
pub fn transform(input: &str, skip_words: &[&str], tones: Tones) -> String {
    let skip: HashSet<String> = skip_words.iter().map(|word| word.to_lowercase()).collect();
    let mut result = String::with_capacity(input.len() + input.len() / 4);
    for (at, line) in input.split('\n').enumerate() {
        if at > 0 {
            result.push('\n');
        }
        transform_line(line, &skip, tones, &mut result);
    }
    result
}
