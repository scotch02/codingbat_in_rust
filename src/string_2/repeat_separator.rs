// https://codingbat.com/prob/p109637
pub fn repeat_separator(word: &str, sep: &str, mut count: usize) -> String {
    if count == 0 {
        return String::new();
    }

    let mut result = String::with_capacity(word.len() * count + sep.len() * (count - 1));

    loop {
        result.push_str(word);

        count -= 1;
        if count == 0 {
            break;
        }

        result.push_str(sep);
    }

    result
}

// fn repeat_separator(word: &str, sep: &str, count: usize) -> String {
//     std::iter::repeat(word)
//         .take(count)
//         .collect::<Vec<_>>()
//         .join(sep)
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_repeat_separator() {
        assert_eq!(repeat_separator("Word", "X", 3), "WordXWordXWord");
        assert_eq!(repeat_separator("This", "And", 2), "ThisAndThis");
        assert_eq!(repeat_separator("This", "And", 1), "This");
    }
}
