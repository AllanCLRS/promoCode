//! Turns whatever a customer types into the canonical lookup key of a voucher,
//! so that " fécho", "Fécho" and "FECHO" all designate the same voucher.

use laravel::str::Str;

/// Same result as the PHP backend's `Str::upper(Str::ascii(trim($code)))` on letters, digits,
/// accents and separators.
///
/// Unusual characters may differ: the transliteration tables are not the same (😀 gives "GRINNING",
/// ™ "TM"), a character with no ASCII form becomes "[?]" where PHP drops it, and inner tabs, line
/// breaks and control characters are kept where PHP turns them into a space or drops them.
pub fn normalize(code: &str) -> String {
    // `ascii` also handles decomposed accents (e + U+0301) and ligatures (Œ, ß).
    trim(code).ascii().to_uppercase()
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

    #[test]
    fn it_flags_a_character_without_ascii_form_instead_of_dropping_it() {
        assert_eq!(normalize("FECHO\u{E000}"), "FECHO[?]");
    }
}
