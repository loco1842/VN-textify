use telex::{Tones, transform};

fn unescape(text: &str) -> String {
    let mut result = String::new();
    let mut chars = text.chars();
    while let Some(ch) = chars.next() {
        if ch != '\\' {
            result.push(ch);
            continue;
        }
        match chars.next() {
            Some('n') => result.push('\n'),
            Some('t') => result.push('\t'),
            Some('\\') => result.push('\\'),
            other => {
                result.push('\\');
                result.extend(other);
            }
        }
    }
    result
}

const CASES: &str = include_str!("../../tests/cases.tsv");
const TONES_ANYWHERE: &str = include_str!("../../tests/cases-tones-anywhere.tsv");

fn cases(file: &str) -> Vec<(String, String)> {
    file.lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| line.split_once('\t').expect("a tab between input and result"))
        .map(|(input, expected)| (unescape(input), unescape(expected)))
        .collect()
}

#[test]
fn matches_the_shared_cases() {
    for (file, tones, least) in [(CASES, Tones::AtEnd, 150), (TONES_ANYWHERE, Tones::Anywhere, 10)] {
        let cases = cases(file);
        assert!(cases.len() > least);
        let wrong: Vec<_> = cases
            .iter()
            .map(|(input, expected)| (input, transform(input, &[], tones), expected))
            .filter(|(_, actual, expected)| actual != *expected)
            .collect();
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}

#[test]
fn leaves_its_own_output_unchanged() {
    for (input, _) in cases(CASES) {
        let once = transform(&input, &[], Tones::AtEnd);
        assert_eq!(transform(&once, &[], Tones::AtEnd), once);
    }
}

#[test]
fn skips_words_by_prefix() {
    assert_eq!(transform("max maxs cais", &["Max"], Tones::AtEnd), "max maxs cái");
}
