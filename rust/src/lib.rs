#![forbid(unsafe_code)]

/// Left-pad a string using the upstream JavaScript library's UTF-16 width.
///
/// A missing or empty pad defaults to a space. For a multi-character pad,
/// the complete pad is repeated once per missing code unit.
pub fn left_pad(input: &str, width: usize, pad: Option<&str>) -> String {
    let missing = width.saturating_sub(input.encode_utf16().count());
    let pad = pad.filter(|text| !text.is_empty()).unwrap_or(" ");
    let mut result = pad.repeat(missing);
    result.push_str(input);
    result
}
