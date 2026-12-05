// Tokens whose compact span representation cannot address their length
// must produce an error instead of silently truncating offsets.

fn tokens(text: &str) -> Vec<Result<xml::Token, xml::Error>> {
    xml::Tokenizer::from(text).collect()
}

fn assert_offset_limit(text: &str) {
    let output = tokens(text);
    let has_error = output.iter().any(Result::is_err);
    assert_eq!(has_error, !cfg!(feature = "full-width-offsets"));
    if !has_error {
        assert_eq!(
            output.last().unwrap().as_ref().unwrap().range().end,
            text.len()
        );
    }
}

#[test]
fn attribute_over_64k_follows_offset_width() {
    let xml = format!("<r a=\"{}\"/>", "x".repeat(70_000));
    assert_offset_limit(&xml);
}

#[cfg(feature = "full-width-offsets")]
#[test]
fn attribute_value_over_64k_roundtrips() {
    let value = "x".repeat(131_072);
    let xml = format!("<r a=\"{}\"/>", value);
    let mut tokens = xml::Tokenizer::from(xml.as_str());

    assert!(matches!(
        tokens.next(),
        Some(Ok(xml::Token::ElementStart { .. }))
    ));
    let xml::Token::Attribute {
        start, value: span, ..
    } = tokens.next().unwrap().unwrap()
    else {
        panic!("expected attribute");
    };
    assert_eq!(span.as_str(&xml, start as usize), value);
    assert_eq!(tokens.next().unwrap().unwrap().range().end, xml.len());
    assert!(tokens.next().is_none());
}

#[test]
fn attribute_under_64k_roundtrips() {
    let value = "x".repeat(65_000);
    let xml = format!("<r a=\"{}\"/>", value);
    let attr = tokens(&xml)
        .into_iter()
        .find_map(|t| match t {
            Ok(xml::Token::Attribute { start, value, .. }) => Some((start, value)),
            _ => None,
        })
        .unwrap();
    assert_eq!(attr.1.as_str(&xml, attr.0 as usize), value);
}

#[test]
fn element_name_over_64k_follows_offset_width() {
    let xml = format!("<{0}></{0}>", "x".repeat(70_000));
    assert_offset_limit(&xml);
}

#[test]
fn close_element_name_over_64k_follows_offset_width() {
    let xml = format!("<r></{}>", "x".repeat(70_000));
    assert_offset_limit(&xml);
}

#[test]
fn pi_content_over_64k_follows_offset_width() {
    let xml = format!("<?pi {}?><r/>", "x".repeat(70_000));
    assert_offset_limit(&xml);
}

#[test]
fn entity_value_over_64k_follows_offset_width() {
    let xml = format!("<!DOCTYPE d [<!ENTITY e \"{}\">]><r/>", "x".repeat(70_000));
    assert_offset_limit(&xml);
}

#[test]
fn text_over_64k_roundtrips() {
    // Text spans are u32-based, so 64 KiB+ must still work.
    let body = "y".repeat(200_000);
    let xml = format!("<r>{}</r>", body);
    let text = tokens(&xml)
        .into_iter()
        .find_map(|t| match t {
            Ok(xml::Token::Text { start, text, .. }) => Some((start, text)),
            _ => None,
        })
        .unwrap();
    assert_eq!(text.1.as_str(&xml, text.0 as usize), body);
}

#[test]
fn comment_over_64k_roundtrips() {
    let body = "y".repeat(200_000);
    let xml = format!("<!--{}--><r/>", body);
    let comment = tokens(&xml)
        .into_iter()
        .find_map(|t| match t {
            Ok(xml::Token::Comment { start, text, .. }) => Some((start, text)),
            _ => None,
        })
        .unwrap();
    assert_eq!(comment.1.as_str(&xml, comment.0 as usize), body);
}

#[test]
fn cdata_over_64k_roundtrips() {
    let body = "y".repeat(200_000);
    let xml = format!("<r><![CDATA[{}]]></r>", body);
    let cdata = tokens(&xml)
        .into_iter()
        .find_map(|t| match t {
            Ok(xml::Token::Cdata { start, text, .. }) => Some((start, text)),
            _ => None,
        })
        .unwrap();
    assert_eq!(cdata.1.as_str(&xml, cdata.0 as usize), body);
}
