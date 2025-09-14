// https://codingbat.com/prob/p177181
pub fn tea_party(tea: u32, candy: u32) -> u32 {
    if tea < 5 || candy < 5 {
        0
    } else if tea >= candy * 2 || candy >= tea * 2 {
        2
    } else {
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tea_party() {
        assert_eq!(tea_party(6, 8), 1);
        assert_eq!(tea_party(3, 8), 0);
        assert_eq!(tea_party(20, 6), 2);
    }
}
