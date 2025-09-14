// https://codingbat.com/prob/p142270
pub fn string_times(s: &str, n: usize) -> String {
    s.repeat(n)
}

// fn string_times(s: &str, n: usize) -> String {
//     let mut result = String::with_capacity(s.len() * n);
//     for _ in 0..n {
//         result.push_str(s);
//     }
//     result
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_string_times() {
        assert_eq!(string_times("Hi", 2), "HiHi");
        assert_eq!(string_times("Hi", 3), "HiHiHi");
        assert_eq!(string_times("Hi", 1), "Hi");
    }
}
