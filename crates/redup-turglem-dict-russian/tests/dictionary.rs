//! Smoke tests over the bundled Russian dictionary.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use redup_turglem::RussianUtf8;

#[test]
fn russian_dictionary_lemmatizes() {
    let lemmatizer = redup_turglem_dict_russian::lemmatizer().unwrap();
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
