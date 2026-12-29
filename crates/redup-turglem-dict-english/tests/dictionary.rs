//! Smoke tests over the bundled English dictionary.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use redup_turglem::{EnglishUtf8, Lemmatizer};

#[test]
fn english_dictionary_lemmatizes() {
    let lemmatizer = Lemmatizer::from_bytes(
        redup_turglem_dict_english::WORDS,
        redup_turglem_dict_english::PREDICTION,
        redup_turglem_dict_english::PARADIGMS,
    )
    .unwrap();
    let forms = lemmatizer.lemmatize::<EnglishUtf8>("books");
    assert_eq!(forms[0].normal_form, "BOOK");
    assert!(forms[0].in_dictionary);
    assert!(lemmatizer.is_known::<EnglishUtf8>("unhappy"));
    assert_eq!(
        lemmatizer
            .lemmatize::<EnglishUtf8>("played")
            .first()
            .unwrap()
            .normal_form,
        "PLAY"
    );
}
