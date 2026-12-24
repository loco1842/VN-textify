use telex::transform;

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

fn cases() -> Vec<(String, String)> {
    include_str!("../../tests/cases.tsv")
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| line.split_once('\t').expect("a tab between input and result"))
        .map(|(input, expected)| (unescape(input), unescape(expected)))
        .collect()
}

#[test]
fn matches_the_shared_cases() {
    let cases = cases();
    assert!(cases.len() > 150);
    let wrong: Vec<_> = cases
        .iter()
        .map(|(input, expected)| (input, transform(input, &[]), expected))
        .filter(|(_, actual, expected)| actual != *expected)
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn leaves_its_own_output_unchanged() {
    for (input, _) in cases() {
        let once = transform(&input, &[]);
        assert_eq!(transform(&once, &[]), once);
    }
}

#[test]
fn skips_words_by_prefix() {
    assert_eq!(transform("max maxs cais", &["Max"]), "max maxs cái");
}
