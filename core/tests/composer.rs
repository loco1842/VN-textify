use telex::{Composer, Update};

/// Types `keys` and returns what the composer shows after each one.
fn shown(keys: &str) -> Vec<String> {
    let mut composer = Composer::new();
    keys.chars().map(|key| composer.type_char(key).composing).collect()
}

/// Types `keys`, where "<" is Backspace, and returns the final text.
fn typed(keys: &str) -> String {
    let mut composer = Composer::new();
    let mut text = String::new();
    for key in keys.chars() {
        let update = if key == '<' { composer.backspace() } else { composer.type_char(key) };
        text.push_str(&update.commit);
        if !update.handled {
            if key == '<' {
                text.pop();
            } else {
                text.push(key);
            }
        }
    }
    text + &composer.finish()
}

#[test]
fn shows_vietnamese_at_every_key() {
    assert_eq!(shown("tieengs"), ["t", "ti", "tie", "tiê", "tiên", "tiêng", "tiếng"]);
    assert_eq!(shown("nguwowif"), ["n", "ng", "ngu", "ngư", "ngưo", "ngươ", "ngươi", "người"]);
    assert_eq!(shown("dduowcj"), ["d", "đ", "đu", "đuo", "đuơ", "đươc", "được"]);
    assert_eq!(shown("tiesng"), ["t", "ti", "tie", "tié", "tién", "tiéng"]);
}

#[test]
fn settles_each_word_when_it_ends() {
    assert_eq!(typed("tooi ddang hocj code, fix bug cho user"), "tôi đang học code, fix bug cho user");
    assert_eq!(typed("book data hero. status"), "book data hero. status");
    assert_eq!(typed("thuowr quyeets VIEETJ"), "thuở quyết VIỆT");
    assert_eq!(typed("he's let's didn't isn't"), "he's let's didn't isn't");
}

#[test]
fn a_later_tone_corrects_an_earlier_one() {
    assert_eq!(typed("tooisf"), "tồi");
    assert_eq!(typed("tooisz"), "tôi");
    assert_eq!(typed("cars virus boss tests horses"), "cars virus boss tests horses");
}

#[test]
fn keeps_abbreviations_with_dd() {
    assert_eq!(typed("ddc 50k dd"), "đc 50k đ");
}

#[test]
fn leaves_code_alone() {
    assert_eq!(typed("a@cos.com /usr/cos x.cos mp3s"), "a@cos.com /usr/cos x.cos mp3s");
    assert_eq!(typed("vaf/hoawcj"), "và/hoặc");
}

#[test]
fn backspace_deletes_the_letter_shown() {
    assert_eq!(typed("tieengs<"), "tiến");
    assert_eq!(typed("hoaf<"), "hò");
    assert_eq!(typed("cuar<"), "củ");
    assert_eq!(typed("vieetj<tj"), "việt");
    assert_eq!(typed("ddi<"), "đ");
    assert_eq!(typed("a<bas"), "bá");
    assert_eq!(typed("cais <<"), "cá");
}

#[test]
fn backspace_with_nothing_composed_goes_to_the_app() {
    assert_eq!(Composer::new().backspace(), Update::default());
}

#[test]
fn restore_brings_back_the_keys() {
    let mut composer = Composer::new();
    "sex".chars().for_each(|key| _ = composer.type_char(key));
    assert_eq!(composer.composing(), "sẽ");
    assert_eq!(composer.restore(), Update { commit: "sex".into(), handled: true, ..Update::default() });
    // Nothing to restore, so Escape keeps its meaning in the app.
    composer.type_char('t');
    assert_eq!(composer.restore(), Update { commit: "t".into(), ..Update::default() });
}

#[test]
fn words_common_in_both_languages_follow_the_line() {
    assert_eq!(typed("the last car"), "the last car");
    assert_eq!(typed("chieesc car nayf"), "chiếc cả này");
    assert_eq!(typed("this is the car\ncar nhaf"), "this is the car\ncả nhà");
}

/// Backspace must remove exactly one letter from any decoded word. (From raw keys it may bring the
/// Vietnamese word back: "vieetje" → "việt".)
#[test]
fn backspace_always_removes_one_letter() {
    let keys = ['a', 'e', 'i', 'o', 'u', 'w', 's', 'j', 'z', 'd', 'n', 'g', 't'];
    let mut seed = 7_u32;
    for _ in 0..200_000 {
        let mut composer = Composer::new();
        let mut raw = String::new();
        for _ in 0..(seed >> 20) % 9 + 1 {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            raw.push(keys[(seed >> 16) as usize % keys.len()]);
            composer.type_char(raw.chars().last().unwrap());
        }
        let before = composer.composing();
        if before == raw {
            continue;
        }
        let after = composer.backspace().composing;
        assert_eq!(after.chars().count() + 1, before.chars().count(), "{before} → {after}");
    }
}
