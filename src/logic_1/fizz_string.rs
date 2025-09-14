// https://codingbat.com/prob/p137136
pub fn fizz_string(s: &str) -> String {
    let mut result = String::new();

    if s.starts_with('f') {
        result += "Fizz"
    }

    if s.ends_with('b') {
        result += "Buzz"
    }

    if result.is_empty() {
        s.to_string()
    } else {
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fizz_string() {
        assert_eq!(fizz_string("fig"), "Fizz");
        assert_eq!(fizz_string("dib"), "Buzz");
        assert_eq!(fizz_string("fib"), "FizzBuzz");
    }
}
