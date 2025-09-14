// https://codingbat.com/prob/p159531
pub fn cigar_party(cigars: i32, is_weekend: bool) -> bool {
    //is_weekend && cigars >= 40 || !is_weekend && cigars >= 40 && cigars <= 60
    //cigars >= 40 && ((!is_weekend && cigars <= 60) || is_weekend)
    cigars >= 40 && (is_weekend || cigars <= 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cigar_party() {
        assert_eq!(cigar_party(30, false), false);
        assert_eq!(cigar_party(50, false), true);
        assert_eq!(cigar_party(70, true), true);
    }
}
