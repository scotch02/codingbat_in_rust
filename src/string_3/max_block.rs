// https://codingbat.com/prob/p179479
pub fn max_block(s: &str) -> usize {
    let mut chars = s.chars();

    let mut prev = if let Some(ch) = chars.next() {
        ch
    } else {
        return 0;
    };

    let mut max_block = 0;
    let mut current_block = 1;

    for ch in chars {
        if ch == prev {
            current_block += 1;
        } else {
            if current_block > 1 {
                max_block = max_block.max(current_block);
            }
            current_block = 1;
        }
        prev = ch;
    }

    max_block = max_block.max(current_block);

    max_block
}

// fn max_block(s: &str) -> usize {
//     let mut chars = s.chars();
//     let mut prev = None;

//     let mut max_block = 0;
//     let mut block = 0;
//     let mut in_block = false;

//     while let Some(ch) = chars.next() {
//         if Some(ch) == prev {
//             if !in_block {
//                 in_block = true;
//                 block += 1;
//             }

//             block += 1;
//         } else {
//             if in_block {
//                 in_block = false;
//                 max_block = max_block.max(block);
//                 block = 0;
//             }
//         }
//         prev = Some(ch);
//     }

//     if in_block {
//         max_block = max_block.max(block);
//     }

//     max_block
// }

// gpt (if the minimum block is one character)
// fn max_block(s: &str) -> usize {
//     let mut max_block = 0;
//     let mut current_block = 0;
//     let mut prev_char = None;

//     for ch in s.chars() {
//         if Some(ch) == prev_char {
//             current_block += 1;
//         } else {
//             current_block = 1;
//             prev_char = Some(ch);
//         }
//         max_block = max_block.max(current_block);
//     }

//     max_block
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_max_block() {
        assert_eq!(max_block("hoopla"), 2);
        assert_eq!(max_block("abbCCCddBBBxx"), 3);
        assert_eq!(max_block(""), 0);

        assert_eq!(max_block("aaa"), 3);

        assert_eq!(max_block("a"), 1);
        assert_eq!(max_block("ab"), 1);
    }
}
