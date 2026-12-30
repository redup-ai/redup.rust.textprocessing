//! Smoke tests over the bundled English dictionary.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use redup_turglem::{EnglishUtf8, LemmaScratch, Lemmatizer};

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

#[test]
fn english_dictionary_scratch_matches_owned_api() {
    let lemmatizer = Lemmatizer::from_bytes(
        redup_turglem_dict_english::WORDS,
        redup_turglem_dict_english::PREDICTION,
        redup_turglem_dict_english::PARADIGMS,
    )
    .unwrap();
    let mut scratch = LemmaScratch::new();
    for word in ["books", "unhappy", "played", "bats", "xyzzy", "don't"] {
        let expected: Vec<_> = lemmatizer
            .lemmatize::<EnglishUtf8>(word)
            .into_iter()
            .map(|item| {
                (
                    item.normal_form,
                    item.paradigm,
                    item.form,
                    item.in_dictionary,
                    item.part_of_speech,
                    item.grammem,
                )
            })
            .collect();
        let actual: Vec<_> = lemmatizer
            .lemmatize_into::<EnglishUtf8>(word, &mut scratch)
            .map(|item| {
                (
                    item.normal_form.to_owned(),
                    item.paradigm,
                    item.form,
                    item.in_dictionary,
                    item.part_of_speech,
                    item.grammem,
                )
            })
            .collect();
        assert_eq!(actual, expected, "word {word:?}");
        assert_eq!(
            lemmatizer.is_known_into::<EnglishUtf8>(word, &mut scratch),
            lemmatizer.is_known::<EnglishUtf8>(word),
            "word {word:?}"
        );
        let first_owned = lemmatizer
            .lemmatize_first::<EnglishUtf8>(word)
            .map(|item| (item.normal_form, item.in_dictionary));
        let first_scratch = lemmatizer
            .lemmatize_first_into::<EnglishUtf8>(word, &mut scratch)
            .map(|item| (item.normal_form.to_owned(), item.in_dictionary));
        assert_eq!(first_scratch, first_owned, "first {word:?}");
    }
}
