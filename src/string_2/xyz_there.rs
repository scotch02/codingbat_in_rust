// https://codingbat.com/prob/p136594
pub fn xyz_there(s: &str) -> bool {
    for (idx, _) in s.match_indices("xyz") {
        if idx == 0 || s.as_bytes()[idx - 1] != b'.' {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_xyz_there() {
        assert_eq!(xyz_there("abcxyz"), true);
        assert_eq!(xyz_there("abc.xyz"), false);
        assert_eq!(xyz_there("xyz.abc"), true);
    }
}
