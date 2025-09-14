// https://codingbat.com/prob/p100369
pub fn common_two(a: &[&str], b: &[&str]) -> usize {
    let mut count = 0;

    let mut a_idx = 0;
    let mut b_idx = 0;

    while a_idx < a.len() && b_idx < b.len() {
        match a[a_idx].cmp(b[b_idx]) {
            std::cmp::Ordering::Greater => {
                b_idx += 1;
            }
            std::cmp::Ordering::Less => {
                a_idx += 1;
            }
            std::cmp::Ordering::Equal => {
                count += 1;
                a_idx += 1;
                b_idx += 1;
            }
        }
    }

    count
}

// fn common_two(a: &[&str], b: &[&str]) -> usize {
//     let mut count = 0;

//     let mut a_idx = 0;
//     let mut b_idx = 0;

//     while a_idx < a.len() && b_idx < b.len() {
//         if a[a_idx] > b[b_idx] {
//             b_idx += 1;
//         } else if a[a_idx] < b[b_idx] {
//             a_idx += 1;
//         } else {
//             count += 1;
//             a_idx += 1;
//             b_idx += 1;
//         }
//     }

//     count
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_common_two() {
        assert_eq!(common_two(&["a", "c", "x"], &["b", "c", "d", "x"]), 2);
        assert_eq!(common_two(&["a", "c", "x"], &["a", "b", "c", "x", "z"]), 3);
        assert_eq!(common_two(&["a", "b", "c"], &["a", "b", "c"]), 3);
    }
}
