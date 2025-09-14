// https://codingbat.com/prob/p177372
pub fn max1020(a: u32, b: u32) -> u32 {
    [a, b]
        .iter()
        .filter(|&&x| (10..=20).contains(&x)) // double dereference
        .max()
        .copied() // converts &u32 to u32
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_max1020() {
        assert_eq!(max1020(11, 19), 19);
        assert_eq!(max1020(19, 11), 19);
        assert_eq!(max1020(11, 9), 11);
    }
}
