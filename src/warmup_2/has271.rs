// https://codingbat.com/prob/p167430
pub fn has_271<T: AsRef<[i32]>>(arr: T) -> bool {
    arr.as_ref().windows(3).any(|w| {
        let n = w[0];
        let plus_five = w[1] == n + 5;
        let approx_minus_one = (w[2] - (n - 1)).abs() <= 2;
        plus_five && approx_minus_one
    })
}

// fn has271<T: AsRef<[i32]>>(arr: T) -> bool {
//     arr.as_ref().windows(3).any(|w| {
//         w[1] == w[0] + 5 && ((w[0]-3)..=(w[0]+3)).contains(&w[2])
//     })
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_has_271() {
        assert_eq!(has_271([1, 2, 7, 1]), true);
        assert_eq!(has_271([1, 2, 8, 1]), false);
        assert_eq!(has_271([2, 7, 1]), true);
    }
}
