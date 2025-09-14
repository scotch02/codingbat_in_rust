// https://codingbat.com/prob/p169260
pub fn has12<T: AsRef<[i32]>>(nums: T) -> bool {
    let mut has_1 = false;

    for &n in nums.as_ref() {
        if n == 1 {
            has_1 = true;
        } else if has_1 && n == 2 {
            return true;
        }
    }

    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_has12() {
        assert_eq!(has12(vec![1, 3, 2]), true);
        assert_eq!(has12([3, 1, 2]), true);
        assert_eq!(has12(&[3, 1, 4, 5, 2]), true);
    }
}
