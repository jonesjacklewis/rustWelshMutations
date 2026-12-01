fn apply_mutation(
    word: &str,
    unmutated_start: &str,
    mutated_start: &str,
    should_capitalize: bool,
) -> String {
    let length_unmutated_start = unmutated_start.len();
    let rest_of_word = &word[length_unmutated_start..];

    let mut mutated_word = mutated_start.to_string() + rest_of_word;
    if should_capitalize && let Some(first) = mutated_word.chars().next() {
        mutated_word = first.to_uppercase().collect::<String>() + &mutated_word[first.len_utf8()..];
    }
    mutated_word
}

fn never_mutate(word: &str) -> bool {
    const EXCEPTION_LETTERS: [&str; 4] = ["ch", "dd", "ph", "th"];

    for &exception in &EXCEPTION_LETTERS {
        if word.starts_with(exception) {
            return true;
        }
    }
    false
}

pub fn soft(word: &str) -> String {
    let lower_word: String = word.to_lowercase();

    if never_mutate(&lower_word) {
        return word.to_string();
    }

    const SOFT_MUTATION_RULES: [(&str, &str); 9] = [
        ("ll", "l"),
        ("rh", "r"),
        ("p", "b"),
        ("t", "d"),
        ("c", "g"),
        ("b", "f"),
        ("d", "dd"),
        ("g", ""),
        ("m", "f"),
    ];

    for (unmutated_start, mutated_start) in &SOFT_MUTATION_RULES {
        if lower_word.starts_with(unmutated_start) {
            return apply_mutation(
                &lower_word,
                unmutated_start,
                mutated_start,
                word.chars().next().is_some_and(|c| c.is_uppercase()),
            );
        }
    }

    word.to_string()
}

pub fn nasal(word: &str) -> String {
    let lower_word: String = word.to_lowercase();

    if never_mutate(&lower_word) {
        return word.to_string();
    }

    const NASAL_MUTATION_RULES: [(&str, &str); 6] = [
        ("p", "mh"),
        ("t", "nh"),
        ("c", "ngh"),
        ("b", "m"),
        ("d", "n"),
        ("g", "ng"),
    ];
    for (unmutated_start, mutated_start) in &NASAL_MUTATION_RULES {
        if lower_word.starts_with(unmutated_start) {
            return apply_mutation(
                &lower_word,
                unmutated_start,
                mutated_start,
                word.chars().next().is_some_and(|c| c.is_uppercase()),
            );
        }
    }

    word.to_string()
}

pub fn aspirate(word: &str) -> String {
    let lower_word: String = word.to_lowercase();

    if never_mutate(&lower_word) {
        return word.to_string();
    }

    const ASPIRATE_MUTATION_RULES: [(&str, &str); 3] = [("p", "ph"), ("t", "th"), ("c", "ch")];

    for (unmutated_start, mutated_start) in &ASPIRATE_MUTATION_RULES {
        if lower_word.starts_with(unmutated_start) {
            return apply_mutation(
                &lower_word,
                unmutated_start,
                mutated_start,
                word.chars().next().is_some_and(|c| c.is_uppercase()),
            );
        }
    }

    word.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mutates_c_to_g() {
        assert_eq!(soft("cath"), "gath");
    }

    #[test]
    fn leaves_ch_alone() {
        assert_eq!(soft("chwaer"), "chwaer");
    }

    #[test]
    fn mutates_p_to_b() {
        assert_eq!(soft("pen"), "ben");
    }

    #[test]
    fn mutates_t_to_d() {
        assert_eq!(soft("tan"), "dan");
    }

    #[test]
    fn mutates_b_to_f() {
        assert_eq!(soft("bat"), "fat");
    }

    #[test]
    fn mutates_d_to_dd() {
        assert_eq!(soft("dog"), "ddog");
    }

    #[test]
    fn mutates_g_to_empty() {
        assert_eq!(soft("go"), "o");
    }

    #[test]
    fn mutates_m_to_f() {
        assert_eq!(soft("man"), "fan");
    }

    #[test]
    fn mutates_ll_to_l() {
        assert_eq!(soft("llan"), "lan");
    }

    #[test]
    fn mutates_rh_to_r() {
        assert_eq!(soft("rhos"), "ros");
    }

    #[test]
    fn leaves_dd_alone() {
        assert_eq!(soft("ddraig"), "ddraig");
    }

    #[test]
    fn leaves_ph_alone() {
        assert_eq!(soft("philosophy"), "philosophy");
    }

    #[test]
    fn leaves_th_alone() {
        assert_eq!(soft("thomas"), "thomas");
    }

    #[test]
    fn preserves_uppercase() {
        assert_eq!(soft("Cath"), "Gath");
    }

    #[test]
    fn preserves_uppercase_double_letters() {
        assert_eq!(soft("Llan"), "Lan");
    }

    #[test]
    fn mutates_p_to_mh() {
        assert_eq!(nasal("pen"), "mhen");
    }

    #[test]
    fn mutates_t_to_nh() {
        assert_eq!(nasal("tan"), "nhan");
    }

    #[test]
    fn mutates_c_to_ngh() {
        assert_eq!(nasal("cath"), "nghath");
    }

    #[test]
    fn mutates_b_to_m() {
        assert_eq!(nasal("bat"), "mat");
    }

    #[test]
    fn mutates_d_to_n() {
        assert_eq!(nasal("dog"), "nog");
    }

    #[test]
    fn mutates_g_to_ng() {
        assert_eq!(nasal("go"), "ngo");
    }

    #[test]
    fn mutates_p_to_ph() {
        assert_eq!(aspirate("pen"), "phen");
    }

    #[test]
    fn mutates_t_to_th() {
        assert_eq!(aspirate("tan"), "than");
    }

    #[test]
    fn mutates_c_to_ch() {
        assert_eq!(aspirate("cath"), "chath");
    }
}
