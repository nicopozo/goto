/// Devuelve los índices (de char) en `text` que matchean `pattern` como subsecuencia.
///
/// El match es case-insensitive y en orden, saltando caracteres intermedios.
/// Devuelve `None` si no matchea.
pub fn fuzzy_match_positions(pattern: &str, text: &str) -> Option<Vec<usize>> {
    let p: Vec<char> = pattern.to_lowercase().chars().collect();
    let t: Vec<char> = text.to_lowercase().chars().collect();
    let mut positions = Vec::with_capacity(p.len());
    let mut ti = 0;
    for pc in p {
        while ti < t.len() && t[ti] != pc {
            ti += 1;
        }
        if ti >= t.len() {
            return None;
        }
        positions.push(ti);
        ti += 1;
    }
    Some(positions)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_subsequence() {
        assert_eq!(fuzzy_match_positions("cw", "cayetano-web"), Some(vec![0, 9]));
    }

    #[test]
    fn matches_scattered_letters() {
        // p(0) r(1) o(2) j(3) e(4) c(5) t(6) s(7) -(8) m(9) a(10) ...
        assert_eq!(
            fuzzy_match_positions("pjm", "projects-manager"),
            Some(vec![0, 3, 9])
        );
    }

    #[test]
    fn matches_letters_across_word() {
        // c(0) a(1) y(2) e(3) t(4) a(5) n(6) o(7) -(8) a(9) p(10) i(11)
        assert_eq!(fuzzy_match_positions("cap", "cayetano-api"), Some(vec![0, 1, 10]));
    }

    #[test]
    fn empty_pattern_matches_with_no_positions() {
        assert_eq!(fuzzy_match_positions("", "foo"), Some(vec![]));
    }

    #[test]
    fn no_match_returns_none() {
        assert_eq!(fuzzy_match_positions("xyz", "foo"), None);
    }

    #[test]
    fn is_case_insensitive() {
        assert_eq!(fuzzy_match_positions("CW", "cayetano-web"), Some(vec![0, 9]));
    }
}
