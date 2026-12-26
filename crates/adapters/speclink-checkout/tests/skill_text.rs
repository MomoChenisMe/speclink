//! `instructions --skill` (spec node-sdk「createEngine 印出技能原稿」): the text is
//! the engine's own, so it asks for no checkout and no Server, and a caller
//! answers it before it looks for either.

use speclink_checkout::{code_of, skill_text};

#[test]
fn it_gives_the_body_of_the_skill() {
    for argv in [&["instructions", "--skill", "tdd"][..], &["instructions", "apply", "--json", "--skill", "audit"]] {
        let verb = speclink_verbs::parse(argv).unwrap();
        let text = skill_text(&verb).expect("it is this verb").unwrap();
        assert_eq!(Some(text), speclink_core::skills::skill_body(argv.last().unwrap()));
    }
}

#[test]
fn a_name_that_is_no_skill_is_not_found() {
    let verb = speclink_verbs::parse(["instructions", "--skill", "no-such-skill"]).unwrap();
    let e = skill_text(&verb).expect("it is this verb").unwrap_err();
    assert_eq!((code_of(&e), e.message.as_str()), ("not_found", "Unknown skill: no-such-skill"));
}

#[test]
fn every_other_verb_is_not_its_to_answer() {
    for argv in [&["instructions", "apply"][..], &["list"]] {
        assert!(skill_text(&speclink_verbs::parse(argv).unwrap()).is_none(), "{argv:?}");
    }
}
