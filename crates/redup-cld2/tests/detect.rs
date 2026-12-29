//! Integration tests for the CLD2 language detector.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use redup_cld2::{
    Cld2Error, DetectOptions, FLAG_BEST_EFFORT, UNKNOWN_LANGUAGE, detect, language_code,
};

const ENGLISH: &str = "Language detection is a hard problem because short texts often do not contain enough statistical evidence to identify the language with high confidence. Longer paragraphs with ordinary sentences are much easier to classify correctly.";
const FRENCH: &str = "Les sanglots longs des violons de l'automne blessent mon coeur d'une langueur monotone. Tout suffocant et blême, quand sonne l'heure, je me souviens des jours anciens et je pleure.";
const GERMAN: &str = "Die Sprache ist ein komplexes System, das sich ständig weiterentwickelt. In diesem Absatz erklären wir, warum die automatische Spracherkennung für kurze Texte schwierig sein kann.";
const RUSSIAN: &str = "Обработка естественного языка включает в себя множество задач, таких как определение языка, токенизация, лемматизация и поиск именованных сущностей. Для надежного результата необходим достаточно длинный текст.";
const SPANISH: &str = "El procesamiento del lenguaje natural incluye muchas tareas diferentes, como la detección de idioma, la tokenización y el análisis gramatical. Los párrafos largos son más fáciles de clasificar.";
const CHINESE: &str = "自然语言处理是计算机科学和人工智能领域中的一个重要研究方向。它研究如何让计算机理解和处理人类语言，包括语言检测、分词、词性标注和机器翻译等任务。";
const JAPANESE: &str = "自然言語処理は、コンピュータが人間の言語を理解し処理するための技術です。言語の検出、形態素解析、品詞タグ付け、機械翻訳など、さまざまな課題があります。";
const ARABIC: &str = "معالجة اللغات الطبيعية هي مجال مهم في علوم الحاسوب والذكاء الاصطناعي. يهدف هذا المجال إلى تمكين الحواسيب من فهم اللغة البشرية ومعالجتها بشكل صحيح.";
const SANSKRIT: &str = "संस्कृतं भाषा भारतस्य प्राचीनतमा भाषा अस्ति। संस्कृतभाषायां बहवः ग्रन्थाः रचिताः सन्ति। एषा भाषा विश्वस्य श्रेष्ठासु भाषासु अन्यतमा मन्यते।";
const MIXED: &str = "This first paragraph is written entirely in English and describes a simple everyday situation in a clear way. It continues with a few more ordinary sentences so that the detector has enough evidence to identify the language of this part of the document with confidence. The second paragraph is entirely in Russian and discusses the weather and the seasons of the year in detail. Вот второй абзац на русском языке, в котором подробно говорится о погоде и временах года в разные месяцы. Зимой идёт снег, весной распускаются цветы, летом бывает жарко, а осенью часто идут дожди.";

fn plain() -> DetectOptions<'static> {
    DetectOptions {
        is_plain_text: true,
        ..DetectOptions::default()
    }
}

#[test]
fn detects_common_languages() {
    let samples = [
        (ENGLISH, "en", 0),
        (FRENCH, "fr", 4),
        (GERMAN, "de", 5),
        (RUSSIAN, "ru", 13),
        (SPANISH, "es", 14),
        (CHINESE, "zh", 16),
        (JAPANESE, "ja", 8),
        (ARABIC, "ar", 54),
    ];
    for (text, code, id) in samples {
        let result = detect(text, plain()).unwrap();
        let primary = result.primary_language();
        assert_eq!(primary.code, code, "sample {code}");
        assert_eq!(primary.language_id, id, "sample {code}");
        assert!(primary.percent > 90, "sample {code}: {}%", primary.percent);
        assert!(primary.score > 0.0, "sample {code}");
        assert!(result.is_reliable, "sample {code}");
        assert!(result.text_bytes > 0, "sample {code}");
    }
}

#[test]
fn detects_languages_from_the_full_tables() {
    // Sanskrit is available only with the full CLD2 tables.
    let result = detect(SANSKRIT, plain()).unwrap();
    assert_eq!(result.primary_language().code, "sa");
    assert_eq!(result.primary_language().language_id, 150);
    assert!(result.primary_language().percent > 90);
}

#[test]
fn reports_chunks_and_can_skip_them() {
    let with_chunks = detect(MIXED, plain()).unwrap();
    assert_eq!(with_chunks.languages[0].code, "en");
    assert_eq!(with_chunks.languages[1].code, "ru");
    assert_eq!(with_chunks.chunks.len(), 2);
    assert_eq!(with_chunks.chunks[0].offset, 0);
    assert_eq!(with_chunks.chunks[0].language_code(), "en");
    assert_eq!(with_chunks.chunks[1].language_code(), "ru");
    assert!(with_chunks.chunks[1].offset > 0);
    assert!(with_chunks.chunks.iter().all(|c| c.length > 0));
    assert!(
        with_chunks
            .chunks
            .iter()
            .all(|c| (c.offset + c.length) as usize <= MIXED.len())
    );

    let without_chunks = detect(
        MIXED,
        DetectOptions {
            collect_chunks: false,
            ..plain()
        },
    )
    .unwrap();
    assert!(without_chunks.chunks.is_empty());
    assert_eq!(without_chunks.languages, with_chunks.languages);
    assert_eq!(without_chunks.is_reliable, with_chunks.is_reliable);
    assert_eq!(without_chunks.text_bytes, with_chunks.text_bytes);
}

#[test]
fn empty_text_is_unknown() {
    let result = detect("", DetectOptions::default()).unwrap();
    assert!(!result.is_reliable);
    assert_eq!(result.text_bytes, 0);
    assert!(result.chunks.is_empty());
    for language in &result.languages {
        assert_eq!(language.language_id, UNKNOWN_LANGUAGE);
        assert_eq!(language.code, "un");
        assert_eq!(language.percent, 0);
        assert_eq!(language.score, 0.0);
    }
}

#[test]
fn hints_and_flags_are_forwarded() {
    let short = "Bonjour tout le monde";
    let plain_result = detect(short, plain()).unwrap();
    assert_eq!(plain_result.primary_language().code, "fr");

    let hinted = detect(
        short,
        DetectOptions {
            content_language_hint: Some("fr"),
            ..plain()
        },
    )
    .unwrap();
    assert_eq!(hinted.primary_language().code, "fr");
    assert!(hinted.primary_language().score > plain_result.primary_language().score);

    let best_effort = detect(
        short,
        DetectOptions {
            flags: FLAG_BEST_EFFORT,
            ..plain()
        },
    )
    .unwrap();
    assert_eq!(best_effort.primary_language().code, "fr");
    assert_eq!(
        detect(
            short,
            DetectOptions {
                tld_hint: Some("fr"),
                ..plain()
            }
        )
        .unwrap()
        .primary_language()
        .code,
        "fr"
    );
}

#[test]
fn html_tags_are_skipped_unless_plain_text_is_set() {
    let html = "<html><body><p>Este es un párrafo en español que describe el contenido de la página web.</p></body></html>";
    let detection = detect(html, DetectOptions::default()).unwrap();
    assert_eq!(detection.primary_language().code, "es");
    assert_eq!(detection.chunks.len(), 1);
}

#[test]
fn rejects_non_interchange_characters() {
    let text = "hello\u{0001}world";
    let err = detect(text, plain()).unwrap_err();
    assert_eq!(
        err,
        Cld2Error::InvalidText {
            valid_prefix_bytes: 5,
            total_bytes: text.len(),
        }
    );
    assert!(err.message().contains("5 of 11"), "{err}");
}

#[test]
fn rejects_nul_in_hints() {
    let err = detect(
        "hello",
        DetectOptions {
            content_language_hint: Some("en\0fr"),
            ..plain()
        },
    )
    .unwrap_err();
    assert_eq!(
        err,
        Cld2Error::HintContainsNul {
            hint: "content language hint"
        }
    );

    let err = detect(
        "hello",
        DetectOptions {
            tld_hint: Some("en\0"),
            ..plain()
        },
    )
    .unwrap_err();
    assert_eq!(err, Cld2Error::HintContainsNul { hint: "TLD hint" });
}

#[test]
fn maps_language_ids_to_codes() {
    assert_eq!(language_code(0), "en");
    assert_eq!(language_code(4), "fr");
    assert_eq!(language_code(13), "ru");
    assert_eq!(language_code(UNKNOWN_LANGUAGE), "un");
    assert_eq!(language_code(999_999), "un");
}
