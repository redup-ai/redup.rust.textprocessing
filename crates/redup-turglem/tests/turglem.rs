//! Integration tests over synthetic turglem dictionary files.
//!
//! No real dictionaries are bundled; the binary automata, prediction tables,
//! and paradigms used here are constructed in memory by the test support
//! module.

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use redup_turglem::{
    Adapter, Automaton, EnglishUtf8, LemmaRef, LemmaScratch, Lemmatized, Lemmatizer, Paradigms,
    RussianUtf8, TurglemError, WordLanguage,
};
use support::{
    EN_DELIM, MafsaBuilder, build_paradigms, dict_key, encode_digits, english_fixture, form,
    prediction_key, russian_fixture,
};

#[test]
fn automaton_supports_lookup_search_and_enumeration() {
    let mut builder = MafsaBuilder::new();
    builder.insert(b"abc").insert(b"abd").insert(b"axy");
    let bytes = builder.to_bytes();
    let automaton = Automaton::from_bytes(&bytes).unwrap();

    assert!(automaton.contains(b"abc"));
    assert!(automaton.contains(b"abd"));
    assert!(!automaton.contains(b"ab"));
    assert!(!automaton.contains(b""));
    assert_eq!(automaton.search(b"zzabcd"), Some((2, &b"abc"[..])));
    assert_eq!(automaton.search(b"nope"), None);

    let mut ints = MafsaBuilder::new();
    ints.insert(&dict_key(b"word", EN_DELIM, 5, 7));
    ints.insert(&dict_key(b"word", EN_DELIM, 12, 3));
    let int_automaton = Automaton::from_bytes(&ints.to_bytes()).unwrap();
    let pairs = int_automaton.enumerate_int_pair(b"word", EN_DELIM);
    assert_eq!(pairs.len(), 2);
    assert!(pairs.contains(&(5, 7)));
    assert!(pairs.contains(&(12, 3)));
    assert!(
        int_automaton
            .enumerate_int_pair(b"missing", EN_DELIM)
            .is_empty()
    );

    let mut plain = MafsaBuilder::new();
    let mut k1 = b"num".to_vec();
    k1.push(EN_DELIM);
    k1.extend_from_slice(&encode_digits(EN_DELIM, 12345));
    plain.insert(&k1);
    let mut k2 = b"num".to_vec();
    k2.push(EN_DELIM);
    k2.extend_from_slice(&encode_digits(EN_DELIM, 7));
    plain.insert(&k2);
    let plain_automaton = Automaton::from_bytes(&plain.to_bytes()).unwrap();
    let mut values = plain_automaton.enumerate_int(b"num", EN_DELIM);
    values.sort_unstable();
    assert_eq!(values, vec![7, 12345]);
}

#[test]
fn adapters_map_words_to_letter_codes() {
    assert_eq!(
        RussianUtf8::to_letters("книги").unwrap(),
        vec![10, 13, 8, 3, 8]
    );
    assert_eq!(
        RussianUtf8::to_letters("ёлка"),
        RussianUtf8::to_letters("елка")
    );
    assert_eq!(RussianUtf8::to_letters("елка").unwrap(), vec![5, 11, 10, 0]);
    assert!(RussianUtf8::to_letters("cat").is_none());
    assert!(RussianUtf8::to_letters("тест1").is_none());
    assert_eq!(RussianUtf8::to_string(&[10, 13, 8, 3, 0]), "КНИГА");
    assert_eq!(RussianUtf8::to_string(&[32]), "-");

    // Ukrainian marker switches е→э and и→ы for the whole word.
    assert_eq!(RussianUtf8::to_letters("еда").unwrap(), vec![5, 4, 0]);
    assert_eq!(RussianUtf8::to_letters("єда").unwrap(), vec![5, 4, 0]);
    assert_eq!(
        RussianUtf8::to_letters("едаі").unwrap(),
        RussianUtf8::to_letters("эдаи").unwrap()
    );
    assert_eq!(RussianUtf8::to_letters("е’").unwrap(), vec![29, 26]);

    assert_eq!(EnglishUtf8::to_letters("Cats").unwrap(), vec![2, 0, 19, 18]);
    assert_eq!(
        EnglishUtf8::to_letters("don't").unwrap(),
        vec![3, 14, 13, 27, 19]
    );
    assert_eq!(EnglishUtf8::to_letters("cat1"), None);
    assert_eq!(EnglishUtf8::to_string(&[2, 0, 19, 18]), "CATS");
    assert_eq!(EnglishUtf8::to_string(&[26, 27]), "-'");

    // Prefix conversion follows the streaming turglem adapters.
    assert_eq!(
        EnglishUtf8::to_letters_prefix("CATCH-22"),
        EnglishUtf8::to_letters("CATCH-").unwrap()
    );
    assert_eq!(
        RussianUtf8::to_letters_prefix("книги!"),
        RussianUtf8::to_letters("книги").unwrap()
    );
    assert_eq!(
        RussianUtf8::to_letters_prefix("еда1і"),
        RussianUtf8::to_letters("еда").unwrap()
    );
    assert_eq!(
        RussianUtf8::to_letters_prefix("едаі1"),
        RussianUtf8::to_letters("едаі").unwrap()
    );
}

#[test]
fn word_language_is_detected_by_alphabet() {
    assert_eq!(WordLanguage::detect("hello"), WordLanguage::English);
    assert_eq!(WordLanguage::detect("hello-world"), WordLanguage::English);
    assert_eq!(WordLanguage::detect("don't"), WordLanguage::Unknown);
    assert_eq!(WordLanguage::detect("привет"), WordLanguage::Russian);
    assert_eq!(WordLanguage::detect("ёжик"), WordLanguage::Russian);
    assert_eq!(WordLanguage::detect("helloмир"), WordLanguage::Unknown);
    assert_eq!(WordLanguage::detect("abc123"), WordLanguage::Unknown);
    assert_eq!(WordLanguage::detect(""), WordLanguage::English);
}

#[test]
fn paradigms_expose_forms() {
    let fixture = english_fixture();
    let paradigms = Paradigms::from_bytes(&fixture.paradigms).unwrap();
    assert_eq!(paradigms.paradigm_count(), 2);
    assert_eq!(paradigms.form_count(0), Some(3));
    assert_eq!(paradigms.form_count(1), Some(2));
    assert_eq!(paradigms.form_count(2), None);

    let data = paradigms.form_data(0, 2).unwrap();
    assert_eq!(data.prefix, EnglishUtf8::to_letters("un").unwrap());
    assert_eq!(data.suffix, EnglishUtf8::to_letters("s").unwrap());
    assert_eq!(data.part_of_speech, 1);
    assert_eq!(data.grammem, 4);
    assert_eq!(paradigms.grammem(0, 1), Some(2));
    assert_eq!(paradigms.part_of_speech(0, 1), Some(0));
    assert!(paradigms.form_data(0, 9).is_none());
    assert!(paradigms.form_data(5, 0).is_none());
}

#[test]
fn lemmatizes_english_words() {
    let fixture = english_fixture();
    let lemmatizer =
        Lemmatizer::from_bytes(&fixture.words, &fixture.prediction, &fixture.paradigms).unwrap();

    let cat = lemmatizer.lemmatize::<EnglishUtf8>("cat");
    assert_eq!(cat.len(), 1);
    assert_eq!(cat[0].normal_form, "CAT");
    assert_eq!((cat[0].paradigm, cat[0].form), (0, 0));
    assert!(cat[0].in_dictionary);
    assert_eq!(cat[0].part_of_speech, 0);
    assert_eq!(cat[0].grammem, 1);

    let cats = lemmatizer.lemmatize::<EnglishUtf8>("Cats");
    assert_eq!(cats.len(), 1);
    assert_eq!(cats[0].normal_form, "CAT");
    assert_eq!((cats[0].paradigm, cats[0].form), (0, 1));
    assert!(cats[0].in_dictionary);
    assert_eq!(cats[0].grammem, 2);

    let uncats = lemmatizer.lemmatize::<EnglishUtf8>("uncats");
    assert_eq!(uncats.len(), 1);
    assert_eq!(uncats[0].normal_form, "CAT");
    assert_eq!((uncats[0].paradigm, uncats[0].form), (0, 2));
    assert_eq!(uncats[0].part_of_speech, 1);
    assert_eq!(uncats[0].grammem, 4);

    // Two dictionary entries for the same word are enumerated in link order.
    let bats = lemmatizer.lemmatize::<EnglishUtf8>("bats");
    assert_eq!(bats.len(), 2);
    assert_eq!(bats[0].normal_form, "BATS");
    assert_eq!((bats[0].paradigm, bats[0].form), (1, 0));
    assert_eq!(bats[0].part_of_speech, 2);
    assert_eq!(bats[0].grammem, 8);
    assert_eq!(bats[1].normal_form, "BAT");
    assert_eq!((bats[1].paradigm, bats[1].form), (0, 1));
    assert_eq!(bats[1].grammem, 2);
    assert_eq!(
        lemmatizer
            .lemmatize_first::<EnglishUtf8>("bats")
            .unwrap()
            .normal_form,
        "BATS"
    );

    // Not in dictionary: suffix stripping finds "cats" and builds from the
    // full input word.
    let scats = lemmatizer.lemmatize::<EnglishUtf8>("scats");
    assert_eq!(scats.len(), 1);
    assert_eq!(scats[0].normal_form, "SCAT");
    assert_eq!((scats[0].paradigm, scats[0].form), (0, 1));
    assert!(!scats[0].in_dictionary);

    // Suffix stripping has no match, prediction by suffix "gs" does.
    let dogs = lemmatizer.lemmatize::<EnglishUtf8>("dogs");
    assert_eq!(dogs.len(), 1);
    assert_eq!(dogs[0].normal_form, "DOG");
    assert_eq!((dogs[0].paradigm, dogs[0].form), (0, 1));
    assert!(!dogs[0].in_dictionary);

    assert!(lemmatizer.lemmatize::<EnglishUtf8>("xyz").is_empty());
    assert!(lemmatizer.lemmatize::<EnglishUtf8>("cat1").is_empty());
    assert!(lemmatizer.lemmatize::<EnglishUtf8>("").is_empty());
    assert!(
        lemmatizer
            .lemmatize_with_prediction::<EnglishUtf8>("dogs", false)
            .is_empty()
    );

    assert!(lemmatizer.is_known::<EnglishUtf8>("cat"));
    assert!(lemmatizer.is_known::<EnglishUtf8>("cats"));
    assert!(!lemmatizer.is_known::<EnglishUtf8>("scats"));
    assert!(!lemmatizer.is_known::<EnglishUtf8>("dogs"));
    assert!(!lemmatizer.is_known::<EnglishUtf8>("cat1"));
}

#[test]
fn builds_english_forms() {
    let fixture = english_fixture();
    let lemmatizer =
        Lemmatizer::from_bytes(&fixture.words, &fixture.prediction, &fixture.paradigms).unwrap();

    assert_eq!(
        lemmatizer
            .build_form::<EnglishUtf8>("cat", 0, 0, 1)
            .as_deref(),
        Some("CATS")
    );
    assert_eq!(
        lemmatizer
            .build_form::<EnglishUtf8>("uncats", 0, 2, 0)
            .as_deref(),
        Some("CAT")
    );
    assert_eq!(
        lemmatizer
            .build_form::<EnglishUtf8>("cat", 0, 0, 2)
            .as_deref(),
        Some("UNCATS")
    );
    assert_eq!(lemmatizer.build_form::<EnglishUtf8>("cat", 0, 0, 9), None);
    assert_eq!(lemmatizer.build_form::<EnglishUtf8>("cat9", 0, 0, 1), None);
}

#[test]
fn lemmatizes_russian_words() {
    let fixture = russian_fixture();
    let lemmatizer =
        Lemmatizer::from_bytes(&fixture.words, &fixture.prediction, &fixture.paradigms).unwrap();

    let knigi = lemmatizer.lemmatize::<RussianUtf8>("книги");
    assert_eq!(knigi.len(), 1);
    assert_eq!(knigi[0].normal_form, "КНИГА");
    assert_eq!((knigi[0].paradigm, knigi[0].form), (0, 1));
    assert!(knigi[0].in_dictionary);
    assert_eq!(knigi[0].part_of_speech, 0);
    assert_eq!(knigi[0].grammem, 2);

    // ё maps to the same letter as е.
    let yolka = lemmatizer.lemmatize::<RussianUtf8>("ёлка");
    assert_eq!(yolka.len(), 1);
    assert_eq!(yolka[0].normal_form, "ЕЛКА");
    assert!(yolka[0].in_dictionary);
    assert!(lemmatizer.is_known::<RussianUtf8>("ёлка"));

    // Prediction suffix "ги" strips the plural ending.
    let figi = lemmatizer.lemmatize::<RussianUtf8>("фиги");
    assert_eq!(figi.len(), 1);
    assert_eq!(figi[0].normal_form, "ФИГА");
    assert!(!figi[0].in_dictionary);

    assert!(lemmatizer.lemmatize::<RussianUtf8>("book").is_empty());
    assert!(!lemmatizer.is_known::<RussianUtf8>("книг"));
}

#[test]
fn loads_dictionary_files_from_disk() {
    let fixture = english_fixture();
    let dir = std::env::temp_dir().join(format!("redup-turglem-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let words_path = dir.join("dict.auto");
    let pred_path = dir.join("prediction.auto");
    let paradigms_path = dir.join("paradigms.bin");
    std::fs::write(&words_path, &fixture.words).unwrap();
    std::fs::write(&pred_path, &fixture.prediction).unwrap();
    std::fs::write(&paradigms_path, &fixture.paradigms).unwrap();

    let lemmatizer = Lemmatizer::load(&words_path, &pred_path, &paradigms_path).unwrap();
    assert_eq!(
        lemmatizer
            .lemmatize::<EnglishUtf8>("dogs")
            .first()
            .unwrap()
            .normal_form,
        "DOG"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn rejects_malformed_files() {
    assert!(matches!(
        Automaton::from_bytes(b"short"),
        Err(TurglemError::InvalidFormat { .. })
    ));
    assert!(Automaton::from_bytes(&[1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0xFF]).is_ok());
    let bad_nodes = 2u32.to_le_bytes();
    let bad_links = 1u32.to_le_bytes();
    let bad = [
        bad_nodes.as_slice(),
        bad_links.as_slice(),
        &0u32.to_le_bytes(),
        &1u32.to_le_bytes(),
        &0xFF00_0000u32.to_le_bytes(),
    ]
    .concat();
    assert!(Automaton::from_bytes(&bad).is_err());

    // A cycle between nodes 1 and 2 is rejected.
    let cycle = [
        3u32.to_le_bytes(),
        6u32.to_le_bytes(),
        // node 0 -> link 0, node 1 -> link 2, node 2 -> link 4
        0u32.to_le_bytes(),
        2u32.to_le_bytes(),
        4u32.to_le_bytes(),
        ((1u32 << 24) | 1).to_le_bytes(),
        0xFF00_0000u32.to_le_bytes(),
        ((2u32 << 24) | 2).to_le_bytes(),
        0xFF00_0000u32.to_le_bytes(),
        ((3u32 << 24) | 1).to_le_bytes(),
        0xFF00_0000u32.to_le_bytes(),
    ]
    .concat();
    let err = Automaton::from_bytes(&cycle).unwrap_err();
    assert!(err.to_string().contains("cycle"), "{err}");

    assert!(Paradigms::from_bytes(b"").is_err());
    assert!(Paradigms::from_bytes(&[0, 0, 0, 0]).is_ok());
    let truncated = build_paradigms(&[vec![form(&[1], &[2], 3, 4)]]);
    assert!(Paradigms::from_bytes(&truncated[..truncated.len() - 3]).is_err());

    let fixture = english_fixture();
    assert!(Lemmatizer::from_bytes(&fixture.words, b"", &fixture.paradigms).is_err());
    assert!(matches!(
        Lemmatizer::load(
            "/nonexistent/dict.auto",
            "/nonexistent/p.auto",
            "/nonexistent/par.bin"
        ),
        Err(TurglemError::Io { .. })
    ));
    let prediction = prediction_key(&[1, 2], EN_DELIM, 0, 1);
    assert!(MafsaBuilder::new().insert(&prediction).to_bytes().len() > 8);
}

fn own(lemma: LemmaRef<'_>) -> Lemmatized {
    Lemmatized {
        normal_form: lemma.normal_form.to_owned(),
        paradigm: lemma.paradigm,
        form: lemma.form,
        in_dictionary: lemma.in_dictionary,
        part_of_speech: lemma.part_of_speech,
        grammem: lemma.grammem,
    }
}

fn assert_lemmatization_equivalence<A: Adapter>(
    lemmatizer: &Lemmatizer,
    scratch: &mut LemmaScratch,
    words: &[&str],
) {
    for &word in words {
        let expected = lemmatizer.lemmatize::<A>(word);
        let actual: Vec<Lemmatized> = lemmatizer
            .lemmatize_into::<A>(word, scratch)
            .map(own)
            .collect();
        assert_eq!(actual, expected, "lemmatize {word:?}");
        assert_eq!(scratch.len(), expected.len(), "scratch len {word:?}");
        assert_eq!(
            scratch.first().map(own),
            expected.first().cloned(),
            "scratch first {word:?}"
        );
        let reversed: Vec<Lemmatized> = scratch.lemmas().rev().map(own).collect();
        let expected_reversed: Vec<Lemmatized> = expected.iter().rev().cloned().collect();
        assert_eq!(reversed, expected_reversed, "reverse iteration {word:?}");
        assert_eq!(
            scratch.lemmas().len(),
            expected.len(),
            "iterator len {word:?}"
        );

        let expected_first = lemmatizer.lemmatize_first::<A>(word);
        let actual_first = lemmatizer.lemmatize_first_into::<A>(word, scratch).map(own);
        assert_eq!(actual_first, expected_first, "lemmatize_first {word:?}");
        assert_eq!(
            scratch.len(),
            usize::from(expected_first.is_some()),
            "scratch state after lemmatize_first {word:?}"
        );

        for use_prediction in [true, false] {
            let expected = lemmatizer.lemmatize_with_prediction::<A>(word, use_prediction);
            let actual: Vec<Lemmatized> = lemmatizer
                .lemmatize_with_prediction_into::<A>(word, use_prediction, scratch)
                .map(own)
                .collect();
            assert_eq!(
                actual, expected,
                "lemmatize_with_prediction {word:?} prediction={use_prediction}"
            );
        }

        assert_eq!(
            lemmatizer.is_known_into::<A>(word, scratch),
            lemmatizer.is_known::<A>(word),
            "is_known {word:?}"
        );
        assert!(scratch.is_empty(), "is_known_into clears results {word:?}");
    }
}

#[test]
fn buffered_lemmatization_matches_allocating_api() {
    let mut scratch = LemmaScratch::new();
    let english = english_fixture();
    let english_lemmatizer =
        Lemmatizer::from_bytes(&english.words, &english.prediction, &english.paradigms).unwrap();
    let english_words = [
        "cat", "Cats", "CATS", "uncats", "bats", "scats", "dogs", "xyz", "cat1", "", "don't",
        "café", "-", "un",
    ];
    assert_lemmatization_equivalence::<EnglishUtf8>(
        &english_lemmatizer,
        &mut scratch,
        &english_words,
    );

    let russian = russian_fixture();
    let russian_lemmatizer =
        Lemmatizer::from_bytes(&russian.words, &russian.prediction, &russian.paradigms).unwrap();
    let russian_words = [
        "книги",
        "КНИГИ",
        "книга",
        "ёлка",
        "елка",
        "фиги",
        "book",
        "книг",
        "еда",
        "едаі",
        "эдаи",
        "",
        "кот-пёс",
        "тест1",
    ];
    assert_lemmatization_equivalence::<RussianUtf8>(
        &russian_lemmatizer,
        &mut scratch,
        &russian_words,
    );
}

fn assert_form_equivalence<A: Adapter>(
    lemmatizer: &Lemmatizer,
    scratch: &mut LemmaScratch,
    words: &[&str],
) {
    for &word in words {
        for paradigm in 0..=2 {
            for source_form in 0..=3 {
                for target_form in 0..=3 {
                    let expected =
                        lemmatizer.build_form::<A>(word, paradigm, source_form, target_form);
                    let actual = lemmatizer
                        .build_form_into::<A>(word, paradigm, source_form, target_form, scratch)
                        .map(str::to_owned);
                    assert_eq!(
                        actual, expected,
                        "build_form {word:?} p={paradigm} s={source_form} t={target_form}"
                    );
                }
            }
        }
    }
}

#[test]
fn buffered_form_building_matches_allocating_api() {
    let mut scratch = LemmaScratch::new();
    let english = english_fixture();
    let lemmatizer =
        Lemmatizer::from_bytes(&english.words, &english.prediction, &english.paradigms).unwrap();
    assert_form_equivalence::<EnglishUtf8>(
        &lemmatizer,
        &mut scratch,
        &["cat", "uncats", "bats", "", "cat1", "don't"],
    );

    let russian = russian_fixture();
    let lemmatizer =
        Lemmatizer::from_bytes(&russian.words, &russian.prediction, &russian.paradigms).unwrap();
    assert_form_equivalence::<RussianUtf8>(
        &lemmatizer,
        &mut scratch,
        &["книги", "ёлка", "фиги", "", "book", "едаі"],
    );
}

#[test]
fn buffered_adapter_conversions_match() {
    fn check<A: Adapter>(words: &[&str], codes: &[u8]) {
        for &word in words {
            let expected = A::to_letters(word);
            let mut buf = vec![99, 98, 97];
            let ok = A::to_letters_into(word, &mut buf);
            assert_eq!(ok, expected.is_some(), "conversion status {word:?}");
            assert_eq!(buf, expected.unwrap_or_default(), "conversion {word:?}");
        }
        let mut text = String::from("x");
        A::push_string(codes, &mut text);
        assert_eq!(text, format!("x{}", A::to_string(codes)));
    }

    check::<RussianUtf8>(
        &[
            "книги",
            "ёлка",
            "еда",
            "едаі",
            "эдаи",
            "е’",
            "",
            "тест1",
            "book",
        ],
        &[0, 5, 31, 32, 33, 255],
    );
    check::<EnglishUtf8>(
        &["Cat", "Cats", "don't", "a-z", "", "cat1", "café"],
        &[0, 25, 26, 27, 28, 255],
    );

    struct UpperUtf8;

    impl Adapter for UpperUtf8 {
        const DELIMITER: u8 = 42;

        fn to_letters(word: &str) -> Option<Vec<u8>> {
            word.chars().map(|c| u8::try_from(c).ok()).collect()
        }

        fn to_letters_prefix(word: &str) -> Vec<u8> {
            word.chars()
                .take_while(|c| c.is_ascii())
                .map(|c| c as u8)
                .collect()
        }

        fn to_string(letters: &[u8]) -> String {
            letters.iter().map(|&b| char::from(b)).collect()
        }
    }

    check::<UpperUtf8>(&["AB", "", "é"], &[65, 66]);
}

#[test]
fn scratch_state_is_reset_between_calls() {
    let fixture = english_fixture();
    let lemmatizer =
        Lemmatizer::from_bytes(&fixture.words, &fixture.prediction, &fixture.paradigms).unwrap();
    let mut scratch = LemmaScratch::default();
    assert!(scratch.is_empty());

    assert_eq!(
        lemmatizer
            .lemmatize_into::<EnglishUtf8>("bats", &mut scratch)
            .count(),
        2
    );
    assert_eq!(scratch.len(), 2);
    assert!(!scratch.is_empty());

    assert_eq!(
        lemmatizer
            .lemmatize_into::<EnglishUtf8>("cat1", &mut scratch)
            .count(),
        0
    );
    assert!(scratch.is_empty());
    assert!(scratch.first().is_none());

    assert_eq!(
        lemmatizer
            .lemmatize_into::<EnglishUtf8>("xyz", &mut scratch)
            .count(),
        0
    );
    assert!(scratch.is_empty());

    assert_eq!(
        lemmatizer
            .lemmatize_into::<EnglishUtf8>("cats", &mut scratch)
            .count(),
        1
    );
    assert!(!scratch.is_empty());
    assert!(lemmatizer.is_known_into::<EnglishUtf8>("cats", &mut scratch));
    assert!(scratch.is_empty());

    scratch.clear();
    assert!(scratch.is_empty());
}
