//! Smoke tests over the bundled Russian dictionary.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use redup_turglem::{Lemmatizer, RussianUtf8};

#[test]
fn russian_dictionary_lemmatizes() {
    let lemmatizer = Lemmatizer::from_bytes(
        redup_turglem_dict_russian::WORDS,
        redup_turglem_dict_russian::PREDICTION,
        redup_turglem_dict_russian::PARADIGMS,
    )
    .unwrap();
    let forms = lemmatizer.lemmatize::<RussianUtf8>("книги");
    assert_eq!(forms[0].normal_form, "КНИГА");
    assert!(forms[0].in_dictionary);
    assert!(lemmatizer.is_known::<RussianUtf8>("ёлка"));
    assert_eq!(
        lemmatizer
            .lemmatize::<RussianUtf8>("ёлка")
            .first()
            .unwrap()
            .normal_form,
        "ЕЛКА"
    );
}
