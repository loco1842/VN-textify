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
fn a_tone_can_follow_the_final_consonant() {
    assert_eq!(typed("tieengsf"), "tiềng");
    assert_eq!(typed("tieengsz vieejtz hojcz"), "tiêng viêt hoc");
    assert_eq!(typed("tieengs<g vietje truongfw"), "tiếng việt trường");
    assert_eq!(typed("sense Perez Hafiz quartz defer defers horst"), "sense Perez Hafiz quartz defer defers horst");
    assert_eq!(typed("cors lexer posix gifs tars terse nextjs"), "cors lexer posix gifs tars terse nextjs");
}

#[test]
fn leaves_the_start_of_code_alone() {
    let code = "hungs@gmail.com car_id max_size caf2 cos=1 src/cos/x";
    assert_eq!(typed(code), code);
}

#[test]
fn leaves_acronyms_with_dd_alone() {
    assert_eq!(typed("DDR5 DDL DDT DDD DDNS ddl"), "DDR5 DDL DDT DDD DDNS ddl");
    assert_eq!(typed("DDAWNG DDi"), "ĐĂNG Đi");
}

#[test]
fn an_apostrophe_waits_for_the_next_key() {
    assert_eq!(typed("Max's car's didn't isn’t"), "Max's car's didn't isn’t");
    assert_eq!(typed("'taast car' nhes"), "'tất cả' nhé");
    assert_eq!(typed("car'<s"), "cars");
    assert_eq!(typed("car'"), "cả'");
}

#[test]
fn leaves_names_with_an_apostrophe_alone() {
    assert_eq!(typed("O'Hara D'Angelos O’Hara he'll"), "O'Hara D'Angelos O’Hara he'll");
    assert_eq!(typed("O'H<Hara cais"), "O'Hara cái");
}

#[test]
fn takes_marks_back_when_the_word_turns_out_to_be_code() {
    let code = "hoaf.nguyen@gmail.com cais-dat@x.vn hoaf+cos@x.vn cos/src/main caf.js cos-cais_x src-cos/a/b";
    assert_eq!(typed(code), code);
    assert_eq!(
        typed("vaf/hoawcj cais-ddos xong rooif. Tooi ddi... cais-, tooi+banj"),
        "và/hoặc cái-đó xong rồi. Tôi đi... cái-, tôi+bạn"
    );
    assert_eq!(typed("hoaf.1990@x.vn hoaf-90a cais-20 cais+1<<x"), "hoaf.1990@x.vn hoaf-90a cái-20 cãi");
    assert_eq!(typed("ta-cos-cais-car's"), "ta-có-cái-car's");
    assert_eq!(shown("vaf/hoawcj").last().unwrap(), "và/hoặc");
}

#[test]
fn backspace_returns_to_a_held_word() {
    assert_eq!(typed("cais-<f"), "cài");
    assert_eq!(typed("cais-d<<<"), "cá");
    assert_eq!(typed("cais.<. cos"), "cái. có");
}

#[test]
fn a_long_line_still_recognizes_code() {
    for length in 200..600 {
        let line = "ta ".repeat(length / 3) + &"-".repeat(length % 3);
        for code in ["hungs@cos.com", "https://a.vn/cos-cais/caf"] {
            assert_eq!(typed(&format!("{line}{code} cais")), format!("{line}{code} cái"));
        }
    }
    let url = format!("https://a.vn/{}/cos-", "x1".repeat(400));
    assert_eq!(typed(&format!("{url}cais cais")), format!("{url}cais cái"));
}

#[test]
fn control_keys_start_afresh() {
    for key in ['\r', '\t', '\u{3}', '\u{19}'] {
        assert_eq!(typed(&format!("a@b.vn{key}cais")), format!("a@b.vn{key}cái"));
    }
}

#[test]
fn deleting_the_space_after_a_url_returns_to_it() {
    assert_eq!(typed("https://a.vn/ <caf "), "https://a.vn/caf ");
    assert_eq!(typed("https://a.vn/ caf "), "https://a.vn/ cà ");
}

#[test]
fn long_runs_pass_through() {
    let run = "a".repeat(100_000);
    assert_eq!(typed(&format!("{run} cais")), format!("{run} cái"));
}

#[test]
fn deleting_a_long_run_starts_afresh() {
    let run = "a".repeat(40);
    assert_eq!(typed(&format!("{run}{}cais tieengs", "<".repeat(40))), "cái tiếng");
}

#[test]
fn letters_after_a_finished_word_belong_to_it() {
    assert_eq!(typed("mas <ter cais"), "máter cái");
    assert_eq!(typed("dd <aay"), "đây");
    assert_eq!(typed("bna <<<anj 'bna <<<anj Tooi <<<ooi quar <<as nghi <<ir"), "bạn 'bạn Tôi quá nghỉ");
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
    // The rest of the word stays as typed too.
    assert_eq!(composer.type_char('y'), Update::default());
    composer.type_char(' ');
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

#[test]
fn restore_spares_the_words_before() {
    let mut composer = Composer::new();
    "vaf/sex".chars().for_each(|key| _ = composer.type_char(key));
    assert_eq!(composer.composing(), "và/sẽ");
    assert_eq!(composer.restore().commit, "và/sex");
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

#[test]
fn numbers_with_joiners_after_a_word_may_still_be_code() {
    for code in ["hoaf.100+123@gmail.com", "hoaf.1990-vn@gmail.com", "hoaf.1.2@gmail.com", "hoaf-12/3+4@x.vn"] {
        assert_eq!(typed(code), code);
    }
    assert_eq!(typed("hoaf.100+123 vaf"), "hòa.100+123 và");
    assert_eq!(typed("hoaf.12/3 nhes"), "hòa.12/3 nhé");
    // Deleting them one at a time returns to the word.
    assert_eq!(typed("hoaf.100+<<<<<s"), "hóa");
    assert_eq!(typed("hoaf.100+1<<2 "), "hòa.1002 ");
}
