use crate::letters::{ACUTE, DOT, is_vowel, lower, tone_of_key, with_case_of, with_tone};
use crate::syllable::{Fit, has_stop_final, rhyme_of, tone_position};

/// No syllable needs more keys than this ("nghieengs"). The cap keeps long input linear.
const MAX_KEYS: usize = 12;

/// What the keys are, which decides how much is forgiven.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    /// A word in finished text, which may well be English.
    Text,
    /// A word still being typed as Vietnamese.
    Typing,
    /// A word that was typed as Vietnamese and is now complete.
    Typed,
}

/// Where a tone key counts as one.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Tones {
    /// Only after the last letter: "ruts" is rút, and "rust" is the English word. A word that
    /// already has a mark can't be English, so "tieesng" is still tiếng.
    #[default]
    AtEnd,
    /// Also in the middle, so "rust" is rút too.
    Anywhere,
}

/// One letter of the result, and the indexes of the keys that made it.
#[derive(Clone, Debug)]
pub struct Letter {
    pub ch: char,
    pub keys: Vec<usize>,
}

impl Letter {
    fn lower(&self) -> char {
        lower(self.ch)
    }

    fn replace(&mut self, ch: char) {
        self.ch = with_case_of(ch, self.ch);
    }

    fn mark(&mut self, ch: char, key: usize) {
        self.replace(ch);
        self.keys.push(key);
    }
}

/// lower, Title and UPPER, plus the "DDi" that holding Shift a little too long produces.
fn has_regular_case(keys: &[char]) -> bool {
    let capitals = keys.iter().take_while(|ch| ch.is_uppercase()).count();
    capitals == keys.len() || (capitals <= 2 && keys[capitals..].iter().all(|ch| ch.is_lowercase()))
}

/// Bounds of the last run of vowels, leaving out the "u" of "qu" and the "i" of "gi".
fn last_vowels(out: &[Letter]) -> Option<(usize, usize)> {
    let vowel = |at: usize| is_vowel(out[at].lower());
    let end = (0..out.len()).rev().find(|&at| vowel(at))? + 1;
    let mut start = end;
    while start > 0 && vowel(start - 1) {
        start -= 1;
    }
    let is_onset = start == 1 && matches!((out[0].lower(), out[1].lower()), ('q', 'u') | ('g', 'i'));
    if is_onset && end - start > 1 {
        start += 1;
    }
    Some((start, end))
}

/// Applies a horn or breve for "w". Returns false when nothing can take it.
fn apply_w(out: &mut [Letter], key: usize) -> bool {
    let Some((start, end)) = last_vowels(out) else { return false };
    let vowels: Vec<char> = out[start..end].iter().map(Letter::lower).collect();

    if let Some(at) = vowels.windows(2).position(|pair| matches!(pair, ['u' | 'ư', 'o'])) {
        out[start + at].replace('ư');
        out[start + at + 1].mark('ơ', key);
        return true;
    }
    // ua → ưa, uu → ưu: the horn goes on the first vowel.
    if matches!(vowels[..], ['u', 'a' | 'u']) {
        out[start].mark('ư', key);
        return true;
    }
    for at in (0..vowels.len()).rev() {
        let marked = match vowels[at] {
            'a' => 'ă',
            'o' => 'ơ',
            'u' => 'ư',
            _ => continue,
        };
        out[start + at].mark(marked, key);
        return true;
    }
    false
}

/// Applies the second key of aa, ee, oo or dd, however far back the first one is.
fn apply_double(out: &mut [Letter], ch: char, key: usize) -> bool {
    let marked = match ch {
        'd' if out.first().is_some_and(|first| first.lower() == 'd') => {
            out[0].mark('đ', key);
            return true;
        }
        'a' => 'â',
        'e' => 'ê',
        'o' => 'ô',
        _ => return false,
    };
    let Some((start, end)) = last_vowels(out) else { return false };
    // "ôa" and "ôe" don't exist, so the last o in "ngoeo" is a letter of its own.
    if ch == 'o' && end - start > 1 && matches!((out[start].lower(), out[start + 1].lower()), ('o', 'a' | 'e')) {
        return false;
    }
    let Some(at) = (start..end).rev().find(|&at| out[at].lower() == ch) else { return false };
    out[at].mark(marked, key);
    true
}

/// "nguwoif" is short for "nguwowif", and an open "ươ" is spelled "uơ": thuở, huơ.
fn settle_horns(out: &mut [Letter], stage: Stage) {
    let Some(at) = out.windows(2).position(|pair| pair[0].lower() == 'ư' && matches!(pair[1].lower(), 'o' | 'ơ'))
    else {
        return;
    };
    let is_open = at + 2 == out.len();
    // "nguwo" is on its way to "người", so an ư with its own w stays while typing.
    if stage == Stage::Typing && is_open && out[at].keys.len() > 1 {
        return;
    }
    out[at].replace(if is_open { 'u' } else { 'ư' });
    if is_open {
        // The horn moves to the "o", and so does the "w" that made it.
        let horn = out[at].keys.split_off(1);
        out[at + 1].keys.extend(horn);
    }
    out[at + 1].replace('ơ');
}

/// đ, đc, đt and the like. Capitals are left alone: DDR, DDL and DDT are names of their own.
fn is_abbreviation(plain: &str, keys: &[char], stage: Stage) -> bool {
    let is_capitals = keys.iter().all(|ch| ch.is_uppercase());
    match plain {
        // "DD" may be the start of "DDAWNG".
        "đ" => stage == Stage::Typing || !is_capitals,
        "đc" | "đk" | "đm" | "đt" | "đv" => !is_capitals,
        _ => false,
    }
}

/// Decodes the keys of one word, or returns `None` when they don't make a possible syllable.
pub fn decode(keys: &[char], stage: Stage, tones: Tones) -> Option<Vec<Letter>> {
    if keys.is_empty() || keys.len() > MAX_KEYS || !has_regular_case(keys) {
        return None;
    }
    let mut out: Vec<Letter> = Vec::with_capacity(keys.len());
    let mut tone = 0;
    let mut tone_keys: Vec<usize> = Vec::new();
    let mut may_go_on = tones == Tones::Anywhere;

    for (at, &typed) in keys.iter().enumerate() {
        let key = lower(typed);
        let has_vowel = out.iter().any(|letter| is_vowel(letter.lower()));
        // While typing, one can also follow a final consonant, to correct a tone ("tieengsf") or to
        // carry on after Backspace ("tieens" + "g").
        let takes_tone =
            has_vowel && (stage != Stage::Text || at + 1 == keys.len() || is_vowel(out[out.len() - 1].lower()));
        if let Some(new_tone) = tone_of_key(key).filter(|_| takes_tone) {
            // In finished text a second tone key means English: "boss", "cars". While typing it
            // corrects the first, but the same key twice in a row means the keys themselves.
            let is_doubled = tone == new_tone && tone_keys.last() == at.checked_sub(1).as_ref();
            if is_doubled || (tone != 0 && stage == Stage::Text) {
                return None;
            }
            // Fewer letters than keys: one of them was a mark.
            may_go_on |= tone_keys.is_empty() && out.len() < at;
            tone = new_tone;
            tone_keys.push(at);
        } else if key == 'z' && tone != 0 && stage != Stage::Text {
            tone = 0;
            tone_keys.push(at);
        } else {
            let applied = if key == 'w' { apply_w(&mut out, at) } else { apply_double(&mut out, key, at) };
            if !applied {
                if tone != 0 && !may_go_on {
                    return None;
                }
                out.push(Letter { ch: typed, keys: vec![at] });
            }
        }
    }
    settle_horns(&mut out, stage);

    let plain: String = out.iter().map(Letter::lower).collect();
    if stage != Stage::Text && tone_keys.is_empty() && is_abbreviation(&plain, keys, stage) {
        return Some(out);
    }
    let fit = if stage == Stage::Typing { Fit::Start } else { Fit::Whole };
    let rhyme = rhyme_of(&plain, fit)?;
    if has_stop_final(rhyme) {
        if tone != 0 && tone != ACUTE && tone != DOT {
            return None;
        }
        // Without a tone it isn't a syllable, so "data" can't be "dât". A leading "dd" is never
        // English, so let that one through.
        // Clearing the tone with "z" asks for exactly that.
        let is_marked = tone_keys.is_empty() && out.len() < keys.len();
        let starts_with_dd = keys.len() > 1 && keys[..2].iter().all(|&ch| lower(ch) == 'd');
        if tone == 0 && is_marked && !starts_with_dd && stage != Stage::Typing {
            return None;
        }
    }
    if !tone_keys.is_empty() {
        let at = out.len() - rhyme.chars().count() + tone_position(rhyme);
        let toned = with_tone(out[at].lower(), tone);
        out[at].replace(toned);
        out[at].keys.append(&mut tone_keys);
    }
    Some(out)
}

pub fn spell(letters: &[Letter]) -> String {
    letters.iter().map(|letter| letter.ch).collect()
}
