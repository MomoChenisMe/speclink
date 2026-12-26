//! `instructions --skill` (spec node-sdk「createEngine 印出技能原稿」): the text is
//! the engine's own, so it asks for no checkout and no Server, and a caller
//! answers it before it looks for either.

use std::cell::RefCell;

use speclink_checkout::{code_of, skill_text};
use speclink_verbs::render::Rendered;

#[test]
fn it_gives_the_body_of_the_skill_and_nothing_else() {
    for argv in [&["instructions", "--skill", "tdd"][..], &["instructions", "apply", "--json", "--skill", "audit"]] {
        let given = RefCell::new(Vec::new());
        let verb = speclink_verbs::parse(argv).unwrap();
        skill_text(&verb, &|piece| given.borrow_mut().push(piece)).expect("it is this verb").unwrap();
        let stdout = speclink_core::skills::skill_body(argv.last().unwrap()).unwrap().to_string();
        assert_eq!(given.into_inner(), [Rendered { stdout, ..Rendered::default() }]);
    }
}

#[test]
fn a_name_that_is_no_skill_is_not_found() {
    let verb = speclink_verbs::parse(["instructions", "--skill", "no-such-skill"]).unwrap();
    let e = skill_text(&verb, &|piece| panic!("gave {piece:?}")).expect("it is this verb").unwrap_err();
    assert_eq!((code_of(&e), e.message.as_str()), ("not_found", "Unknown skill: no-such-skill"));
}

#[test]
fn every_other_verb_is_not_its_to_answer() {
    for argv in [&["instructions", "apply"][..], &["list"]] {
        let verb = speclink_verbs::parse(argv).unwrap();
        assert!(skill_text(&verb, &|piece| panic!("gave {piece:?}")).is_none(), "{argv:?}");
    }
}
