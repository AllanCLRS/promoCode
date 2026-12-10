//! Turns whatever a customer types into the canonical lookup key of a voucher,
//! so that " fécho", "Fécho" and "FECHO" all designate the same voucher.

/// Same result as the PHP backend's `Str::upper(Str::ascii(trim($code)))`.
pub fn normalize(code: &str) -> String {
    // Transliterates accents, decomposed accents (e + U+0301) and ligatures (Œ, ß), and drops
    // what has no ASCII form, where the framework's `Str::ascii` would write "[?]".
    let ascii = deunicode::deunicode_with_tofu(trim(code), "");

    ascii
        .replace("\r\n", " ")
        .chars()
        .map(|c| if matches!(c, '\t' | '\n' | '\r') { ' ' } else { c })
        .filter(|c| c.is_ascii() && !c.is_ascii_control())
        .collect::<String>()
        .to_ascii_uppercase()
}

/// Strips the whitespace PHP's `trim()` strips around a typed code, inner spaces excepted.
pub fn trim(code: &str) -> &str {
    code.trim_matches([' ', '\t', '\n', '\r', '\0', '\x0B'])
}

#[cfg(test)]
mod tests {
    use super::normalize;

    #[test]
    fn it_normalizes_a_typed_code_into_its_lookup_key() {
        let cases = [
            ("already normalized", "FECHO", "FECHO"),
            ("lowercase", "fechopair", "FECHOPAIR"),
            ("precomposed accent", "FÉCHO", "FECHO"),
            ("lowercase accent", "fécho", "FECHO"),
            ("decomposed accent (e + U+0301)", "Fe\u{0301}cho", "FECHO"),
            ("surrounding whitespace", "  fécho \t\n", "FECHO"),
            ("ligature", "Œuvre", "OEUVRE"),
            ("separators kept", "ça-va_1", "CA-VA_1"),
        ];

        for (case, typed, expected) in cases {
            assert_eq!(normalize(typed), expected, "{case}");
        }
    }

    #[test]
    fn it_keeps_inner_whitespace_which_is_part_of_the_code() {
        assert_eq!(normalize("fé cho"), "FE CHO");
    }
}
