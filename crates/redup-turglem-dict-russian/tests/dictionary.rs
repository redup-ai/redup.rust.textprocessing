//! Smoke tests over the bundled Russian dictionary.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use redup_turglem::{LemmaScratch, Lemmatizer, RussianUtf8};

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

#[test]
fn russian_dictionary_scratch_matches_owned_api() {
    let lemmatizer = Lemmatizer::from_bytes(
        redup_turglem_dict_russian::WORDS,
        redup_turglem_dict_russian::PREDICTION,
        redup_turglem_dict_russian::PARADIGMS,
    )
    .unwrap();
    let mut scratch = LemmaScratch::new();
    for word in ["книги", "ёлка", "фиги", "яблоко", "несуществующееслово"]
    {
        let expected: Vec<_> = lemmatizer
            .lemmatize::<RussianUtf8>(word)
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
            .lemmatize_into::<RussianUtf8>(word, &mut scratch)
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
            lemmatizer.is_known_into::<RussianUtf8>(word, &mut scratch),
            lemmatizer.is_known::<RussianUtf8>(word),
            "word {word:?}"
        );
        let first_owned = lemmatizer
            .lemmatize_first::<RussianUtf8>(word)
            .map(|item| (item.normal_form, item.in_dictionary));
        let first_scratch = lemmatizer
            .lemmatize_first_into::<RussianUtf8>(word, &mut scratch)
            .map(|item| (item.normal_form.to_owned(), item.in_dictionary));
        assert_eq!(first_scratch, first_owned, "first {word:?}");
    }
}
