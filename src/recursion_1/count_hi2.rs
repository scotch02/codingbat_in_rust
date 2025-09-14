// https://codingbat.com/prob/p143900
/// Count recursively the total number of "abc" and "aba" substrings that appear in the given string.
use std::str::Chars;

pub fn count_hi2(s: &str) -> usize {
    fn helper(chars: &mut Chars, prev: Option<char>, count: usize) -> usize {
        match chars.next() {
            Some('h') => {
                // If the next character is 'i', and there is no 'x' before 'h', increment the counter
                if let Some('i') = chars.clone().next()
                    && prev != Some('x')
                {
                    return helper(chars, Some('i'), count + 1);
                }

                helper(chars, Some('h'), count)
            }
            Some(ch) => helper(chars, Some(ch), count), // Just move on
            None => count,                              // Base of recursion: end of string
        }
    }

    let mut chars = s.chars();
    helper(&mut chars, None, 0)
}

// fn count_hi2_(result: usize, chars: &[char], idx: usize) -> usize {
//     if idx + 1 >= chars.len() {
//         return result
//     }
//     // let new_result = result + (chars[idx] == 'h' && chars[idx + 1] == 'i' && (idx == 0 || chars[idx - 1] != 'x')) as usize;
//     let is_valid_hi = chars[idx] == 'h' && chars[idx + 1] == 'i' && chars.get(idx.wrapping_sub(1)) != Some(&'x');
//     let new_result = result + is_valid_hi as usize;

//     count_hi2_(new_result, chars, idx + 1)
// }

// fn count_hi2(s: &str) -> usize {
//     let chars: Vec<char> = s.chars().collect();
//     count_hi2_(0, &chars, 0)
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_count_hi2() {
        assert_eq!(count_hi2("ahixhi"), 1);
        assert_eq!(count_hi2("ahibhi"), 2);
        assert_eq!(count_hi2("xhixhi"), 0);
        assert_eq!(count_hi2(""), 0);
        assert_eq!(count_hi2("😃hixhi"), 1);
        assert_eq!(count_hi2("ahi😃hi"), 2);
        assert_eq!(count_hi2("xhixhi"), 0);
    }
}
