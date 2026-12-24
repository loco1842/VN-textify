use std::collections::HashSet;
use std::sync::LazyLock;

use crate::letters::{is_vowel, unmarked};

const ONSETS: &[&str] = &[
    "", "b", "c", "ch", "d", "đ", "g", "gh", "gi", "h", "k", "kh", "kr", "l", "m", "n", "ng", "ngh", "nh", "p", "ph",
    "qu", "r", "s", "t", "th", "tr", "v", "x",
];

/// Whether a syllable can go on from these consonants. "q" counts, as the start of "qu".
pub fn is_onset(letters: &str) -> bool {
    ONSETS.iter().any(|onset| onset.starts_with(letters))
}

/// Every rhyme of the Vietnamese syllable, without its tone. The set is closed.
const RHYMES: &str = "
    a ac ach ai ak am an ang anh ao ap at au ay
    ă ăc ăk ăm ăn ăng ăp ăt
    â âc âk âm ân âng âp ât âu ây
    e ec em en eng eo ep et
    ê êch êm ên ênh êp êt êu
    i ia ich im in inh ip it iu iêc iêm iên iêng iêp iêt iêu
    o oc oi ok om on ong op ot
    oa oac oach oai oam oan oang oanh oao oap oat oay oăc oăm oăn oăng oăp oăt oe oem oen oeo oet
    ô ôc ôi ôk ôm ôn ông ôp ôt
    ơ ơi ơm ơn ơp ơt
    u ua uc ui uk um un ung up ut
    uâ uân uâng uât uây uê uêch uên uênh uêu uôc uôi uôm uôn uông uôt uơ
    uy uya uych uyn uynh uyp uyt uyu uyên uyêt
    ư ưa ưc ưi ưm ưn ưng ưt ưu ươc ươi ươm ươn ương ươp ươt ươu
    y yêm yên yêng yêt yêu";

static RHYME_SET: LazyLock<HashSet<&str>> = LazyLock::new(|| RHYMES.split_whitespace().collect());

/// How finished a syllable has to be.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Fit {
    /// A complete rhyme.
    Whole,
    /// The start of one, whose marks may still be missing: "ie" on the way to "iêng".
    Start,
}

/// Whether `typed` can still grow into `rhyme` by adding marks and letters.
fn grows_into(typed: &str, rhyme: &str) -> bool {
    let mut target = rhyme.chars();
    typed.chars().all(|ch| target.next().is_some_and(|goal| ch == goal || ch == unmarked(goal)))
}

fn is_rhyme(rhyme: &str, fit: Fit) -> bool {
    RHYME_SET.contains(rhyme)
        || (fit == Fit::Start && !rhyme.is_empty() && RHYME_SET.iter().any(|goal| grows_into(rhyme, goal)))
}

/// Splits a toneless lowercase syllable and returns its rhyme, or `None` if it can't be Vietnamese.
pub fn rhyme_of(word: &str, fit: Fit) -> Option<&str> {
    let mut cuts: Vec<usize> = word.char_indices().map(|(at, _)| at).take(4).collect();
    while let Some(cut) = cuts.pop() {
        let (onset, rhyme) = word.split_at(cut);
        if !ONSETS.contains(&onset) {
            continue;
        }
        // The u of "qu" can serve the rhyme too ("quyên"), but not as its only vowel.
        let shares_u = onset == "qu" && rhyme.starts_with(is_vowel) && is_rhyme(&format!("u{rhyme}"), fit);
        if !is_rhyme(rhyme, fit) && !shares_u {
            continue;
        }
        // These sounds are spelled k-, qu- and gh-.
        let misspelled = match onset {
            "c" => rhyme.starts_with(['e', 'ê', 'i', 'y']) || rhyme.starts_with("oe"),
            "g" => rhyme.starts_with(['e', 'ê', 'y']),
            _ => false,
        };
        return (!misspelled).then_some(rhyme);
    }
    None
}

/// Whether the rhyme ends in c, ch, k, p or t, which only take sắc or nặng.
pub fn has_stop_final(rhyme: &str) -> bool {
    rhyme.ends_with(['c', 'k', 'p', 't']) || rhyme.ends_with("ch")
}

/// Index, in characters, of the vowel in `rhyme` that carries the tone.
pub fn tone_position(rhyme: &str) -> usize {
    let letters: Vec<char> = rhyme.chars().collect();
    // The marked vowel is the nucleus; in "ươ" that is the second one.
    if let Some(at) = letters.iter().rposition(|&ch| unmarked(ch) != ch) {
        return at;
    }
    let vowels = letters.iter().filter(|&&ch| is_vowel(ch)).count();
    // Unfinished iê, yê, uê and uô: their mark is still to come, but the tone won't move.
    let awaits_mark = matches!(rhyme, "ie" | "ye" | "ue" | "uo");
    usize::from(vowels == 3 || awaits_mark || (vowels == 2 && vowels < letters.len()))
}
