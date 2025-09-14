// https://codingbat.com/prob/p151713
pub fn mix_start(s: &str) -> bool {
    let mut iter = s.chars().skip(1);
    if let Some(ch1) = iter.next()
        && let Some(ch2) = iter.next()
    {
        return ch1 == 'i' && ch2 == 'x';
    }
    false
}

// // GPT
// fn mix_start(s: &str) -> bool {
//     s.char_indices()
//         .nth(1) // Second character (character index 1)
//         .map(|(start, _)| s.get(start..start + 2) == Some("ix"))
//         .unwrap_or(false)
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mix_start() {
        assert_eq!(mix_start(""), false);
        assert_eq!(mix_start("m"), false);
        assert_eq!(mix_start("mi"), false);
        assert_eq!(mix_start("mix"), true);
        assert_eq!(mix_start("mix snacks"), true);
        assert_eq!(mix_start("pix snacks"), true);
        assert_eq!(mix_start("piz snacks"), false);
        assert_eq!(mix_start("👋ix snacks"), true);
    }
}
