//! Integration tests for the turglem dictionary compiler.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use redup_turglem::{EnglishUtf8, Lemmatizer, Paradigms, RussianUtf8};
use redup_turglem_compiler::{CompileError, Language, compile, compile_language};

const EN_PARADIGMS: &str = r#"<paradigms>
  <paradigm id="0">
    <f pr="0" id="0" s="" g="1" ps="0" />
    <f pr="0" id="1" s="s" g="2" ps="0" />
    <f pr="0" id="2" p="un" s="s" g="4" ps="1" />
  </paradigm>
</paradigms>
"#;

const EN_LEMMAS: &str = r#"<lemmas>
  <l id="cat" p="0" />
  <l id="CATCH-22" p="0" />
</lemmas>
"#;

const RU_PARADIGMS: &str = r#"<paradigms>
  <paradigm id="0">
    <f pr="0" id="0" s="А" g="1" ps="0" />
    <f pr="0" id="1" s="И" g="2" ps="0" />
  </paradigm>
</paradigms>
"#;

const RU_LEMMAS: &str = r#"<lemmas>
  <l id="КНИГ" p="0" />
</lemmas>
"#;

#[test]
fn compiles_usable_english_dictionary() {
    let compiled = Language::English.compile(EN_PARADIGMS, EN_LEMMAS).unwrap();
    let lemmatizer =
        Lemmatizer::from_bytes(&compiled.words, &compiled.prediction, &compiled.paradigms).unwrap();

    let cats = lemmatizer.lemmatize::<EnglishUtf8>("cats");
    assert_eq!(cats.len(), 1);
    assert_eq!(cats[0].normal_form, "CAT");
    assert!(cats[0].in_dictionary);
    assert!(lemmatizer.is_known::<EnglishUtf8>("uncats"));

    // The over-long/unsupported suffix in the XML follows the original
    // prefix-truncating adapter rule during compilation.
    assert!(lemmatizer.is_known::<EnglishUtf8>("CATCH-"));

    // "ts" is recorded by prediction statistics for form 1.
    let pets = lemmatizer.lemmatize::<EnglishUtf8>("pets");
    assert_eq!(pets.len(), 1);
    assert_eq!(pets[0].normal_form, "PET");
    assert!(!pets[0].in_dictionary);

    let paradigms = Paradigms::from_bytes(&compiled.paradigms).unwrap();
    assert_eq!(paradigms.paradigm_count(), 1);
    assert_eq!(paradigms.form_count(0), Some(3));
    let form = paradigms.form_data(0, 2).unwrap();
    assert_eq!(form.prefix, vec![20, 13]); // "un"
    assert_eq!(form.suffix, vec![18]); // "s"
    assert_eq!(form.part_of_speech, 1);
    assert_eq!(form.grammem, 4);
}

#[test]
fn compiles_usable_russian_dictionary() {
    let compiled = compile_language(Language::Russian, RU_PARADIGMS, RU_LEMMAS).unwrap();
    let lemmatizer =
        Lemmatizer::from_bytes(&compiled.words, &compiled.prediction, &compiled.paradigms).unwrap();

    let forms = lemmatizer.lemmatize::<RussianUtf8>("книги");
    assert_eq!(forms.len(), 1);
    assert_eq!(forms[0].normal_form, "КНИГА");
    assert!(forms[0].in_dictionary);
    assert!(lemmatizer.is_known::<RussianUtf8>("книга"));
    assert!(lemmatizer.is_known::<RussianUtf8>("книги"));
}

#[test]
fn writes_zero_padded_paradigm_records() {
    // One paradigm, one form: prefix "A" (0), suffix "B" (1), pos 2, grammem 1.
    let xml = r#"<paradigms><paradigm id="0"><f id="0" s="B" g="1" ps="2" p="A" /></paradigm></paradigms>"#;
    let lemmas = r#"<lemmas><l id="X" p="0" /></lemmas>"#;
    let compiled = Language::English.compile(xml, lemmas).unwrap();
    assert_eq!(
        compiled.paradigms,
        vec![
            1, 0, 0, 0, // paradigm count
            2, 0, 0, 0, // paradigm 0 block starts at header index 2
            1, 0, 0, 0, // one form
            16, 0, 0, 0, // form record starts at byte 16
            0, 2, 1, 1, // alignment, pos, prefix len, suffix len
            1, 0, 0, 0, 0, 0, 0, 0, // grammem
            0, 1, // prefix "A", suffix "B"
            0, 0, // zero padding to 4-byte boundary
        ]
    );
}

#[test]
fn compilation_is_deterministic() {
    let first = compile::<EnglishUtf8>(EN_PARADIGMS, EN_LEMMAS).unwrap();
    let second = compile::<EnglishUtf8>(EN_PARADIGMS, EN_LEMMAS).unwrap();
    assert_eq!(first, second);
}

#[test]
fn reports_xml_and_format_errors() {
    assert!(matches!(
        compile::<EnglishUtf8>("<paradigms>", EN_LEMMAS),
        Err(CompileError::Xml(_))
    ));
    assert!(matches!(
        compile::<EnglishUtf8>("<other/>", EN_LEMMAS),
        Err(CompileError::XmlStructure { .. })
    ));
    assert!(matches!(
        compile::<EnglishUtf8>("<paradigms/>", "<other/>"),
        Err(CompileError::XmlStructure { .. })
    ));
    assert!(matches!(
        compile::<EnglishUtf8>(
            r#"<paradigms><paradigm><f s="" g="1" /></paradigm></paradigms>"#,
            "<lemmas/>"
        ),
        Err(CompileError::MissingAttribute {
            element: "f",
            attribute: "ps"
        })
    ));
    assert!(matches!(
        compile::<EnglishUtf8>(
            r#"<paradigms><paradigm><f s="" g="1" ps="x" /></paradigm></paradigms>"#,
            "<lemmas/>"
        ),
        Err(CompileError::InvalidNumber {
            element: "f",
            attribute: "ps",
            ..
        })
    ));
    assert!(matches!(
        compile::<EnglishUtf8>("<paradigms/>", r#"<lemmas><l id="x" p="7" /></lemmas>"#),
        Err(CompileError::ParadigmOutOfRange {
            paradigm: 7,
            count: 0,
            ..
        })
    ));
    assert_eq!(Language::parse("RU"), Some(Language::Russian));
    assert_eq!(Language::parse("english"), Some(Language::English));
    assert_eq!(Language::parse("de"), None);
    assert_eq!(Language::Russian.name(), "russian");
}

#[test]
fn command_line_writes_and_checks_files() {
    let dir = std::env::temp_dir().join(format!(
        "redup-turglem-compiler-test-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let paradigms_xml = dir.join("paradigms.xml");
    let lemmas_xml = dir.join("lemmas.xml");
    let words_out = dir.join("dict.auto");
    let paradigms_out = dir.join("paradigms.bin");
    let prediction_out = dir.join("prediction.auto");
    std::fs::write(&paradigms_xml, EN_PARADIGMS).unwrap();
    std::fs::write(&lemmas_xml, EN_LEMMAS).unwrap();

    let exe = env!("CARGO_BIN_EXE_redup-turglem-compiler");
    let status = std::process::Command::new(exe)
        .args([
            "english",
            paradigms_xml.to_str().unwrap(),
            lemmas_xml.to_str().unwrap(),
            words_out.to_str().unwrap(),
            paradigms_out.to_str().unwrap(),
            prediction_out.to_str().unwrap(),
        ])
        .status()
        .unwrap();
    assert!(status.success());
    assert!(words_out.is_file());
    assert!(paradigms_out.is_file());
    assert!(prediction_out.is_file());

    let check = std::process::Command::new(exe)
        .args([
            "english",
            paradigms_xml.to_str().unwrap(),
            lemmas_xml.to_str().unwrap(),
            words_out.to_str().unwrap(),
            paradigms_out.to_str().unwrap(),
            prediction_out.to_str().unwrap(),
            "--check",
        ])
        .status()
        .unwrap();
    assert!(check.success());

    std::fs::write(&words_out, b"stale").unwrap();
    let check = std::process::Command::new(exe)
        .args([
            "english",
            paradigms_xml.to_str().unwrap(),
            lemmas_xml.to_str().unwrap(),
            words_out.to_str().unwrap(),
            paradigms_out.to_str().unwrap(),
            prediction_out.to_str().unwrap(),
            "--check",
        ])
        .status()
        .unwrap();
    assert!(!check.success());

    let _ = std::fs::remove_dir_all(&dir);
}
