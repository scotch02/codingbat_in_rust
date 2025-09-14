// https://codingbat.com/prob/p199171
pub fn count_yz(s: &str) -> usize {
    let mut chars = s.chars();

    let mut maybe_current = chars.next();
    let mut maybe_next = chars.next();

    let mut count = 0;

    while let [Some(mut current), Some(next)] = [maybe_current, maybe_next] {
        current = current.to_ascii_lowercase();
        if !next.is_alphabetic() && (current == 'y' || current == 'z') {
            count += 1;
        }

        maybe_current = maybe_next;
        maybe_next = chars.next();
    }

    if let Some(mut current) = maybe_current {
        current = current.to_ascii_lowercase();
        if current == 'y' || current == 'z' {
            count += 1;
        }
    }

    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_count_yz() {
        assert_eq!(count_yz("fez day"), 2);
        assert_eq!(count_yz("day fez"), 2);
        assert_eq!(count_yz("day fyyyz"), 2);
    }
}
