use super::{Interner, lex, tokenize};
use crate::config::CloneConfig;
use crate::model::Language;

#[test]
fn a_raw_string_keeps_a_cyrillic_backslash() {
    let source = "fn path() { let line = r#\"see `план\\браузер.md`.\"#; }";
    let tokens = tokenize(
        source,
        Language::Rust,
        CloneConfig::default(),
        &mut Interner::default(),
    )
    .expect("cyrillic raw string");
    assert!(tokens.strict.len() > 3, "{tokens:?}");
    let lexed = lex(source, Language::Rust, CloneConfig::default()).expect("lex");
    let texts = lexed
        .iter()
        .map(|token| &source[token.position.start_byte..token.position.end_byte])
        .collect::<Vec<_>>();
    assert!(
        texts.iter().any(|text| text.contains("план\\браузер")),
        "{texts:?}"
    );
}

#[test]
fn an_escape_of_a_multibyte_scalar_stays_on_a_char_boundary() {
    let source = "let text = \"путь\\б и \\😀 и €\"; fn функция(値: u32) { значение }";
    let lexed = lex(source, Language::Rust, CloneConfig::default()).expect("wide unicode");
    for token in &lexed {
        assert!(
            source.is_char_boundary(token.position.start_byte)
                && source.is_char_boundary(token.position.end_byte),
            "{token:?}"
        );
    }
    let texts = lexed
        .iter()
        .map(|token| &source[token.position.start_byte..token.position.end_byte])
        .collect::<Vec<_>>();
    assert!(texts.contains(&"функция"), "{texts:?}");
    assert!(texts.contains(&"値"), "{texts:?}");
    assert!(texts.iter().any(|text| text.contains('б')), "{texts:?}");
}

#[test]
fn non_ascii_punctuation_always_advances() {
    let source = "fn пример() { let значение = 1; } — доказательство";
    let tokens = tokenize(
        source,
        Language::Rust,
        CloneConfig::default(),
        &mut Interner::default(),
    )
    .unwrap();
    assert!(!tokens.strict.is_empty());
    assert!(tokens.strict.len() < source.len());
}

#[test]
fn typescript_operators_and_numeric_signs_are_distinct_tokens() {
    let source = "const value = 1+2-3e-4; if (value !== 0 && value >>= 1) {}";
    let tokens = lex(source, Language::TypeScript, CloneConfig::default()).unwrap();
    let text = tokens
        .iter()
        .map(|token| &source[token.position.start_byte..token.position.end_byte])
        .collect::<Vec<_>>();
    assert!(text.windows(3).any(|part| part == ["1", "+", "2"]));
    assert!(text.contains(&"3e-4"));
    assert!(text.contains(&"!=="));
    assert!(text.contains(&"&&"));
    assert!(text.contains(&">>="));
}
