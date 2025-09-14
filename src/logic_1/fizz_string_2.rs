// https://codingbat.com/prob/p115243
pub fn fizz_string_2(num: u32) -> String {
    let mut result = String::new();

    if num % 3 == 0 {
        result.push_str("Fizz");
    }

    if num % 5 == 0 {
        result.push_str("Buzz");
    }

    if result.is_empty() {
        result = num.to_string();
    }

    format!("{}!", result)
}

// fn fizz_string_2(num: u32) -> String {
//     let mut result = String::new();
//
//     if num % 3 == 0 {
//         result += "Fizz";
//     }
//
//     if num % 5 == 0 {
//         result += "Buzz";
//     }
//
//     if result.is_empty() {
//         result = num.to_string();
//     }
//
//     result + "!"
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fizz_string_2() {
        assert_eq!(fizz_string_2(1), "1!");
        assert_eq!(fizz_string_2(2), "2!");
        assert_eq!(fizz_string_2(3), "Fizz!");
    }
}
