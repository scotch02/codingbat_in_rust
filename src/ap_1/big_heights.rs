// https://codingbat.com/prob/p197710
pub fn big_heights(heights: &[u32], start: usize, end: usize) -> u32 {
    let mut count = 0;
    for i in start..end {
        if heights[i].abs_diff(heights[i + 1]) >= 5 {
            count += 1;
        }
    }
    count
}

// fn big_heights(heights: &[u32], start: usize, end: usize) -> u32 {
//     let mut count = 0;
//     for idx in start..end {
//         if  (heights[idx] > heights[idx + 1]
//             && heights[idx] - heights[idx + 1] >= 5)
//             ||
//             ( heights[idx + 1] > heights[idx]
//                 && heights[idx + 1] - heights[idx] >= 5)
//         {
//             count += 1;
//         }
//     }
//     count
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_big_heights() {
        assert_eq!(big_heights(&[5, 3, 6, 7, 2], 2, 4), 1);
        assert_eq!(big_heights(&[5, 3, 6, 7, 2], 0, 1), 0);
        assert_eq!(big_heights(&[5, 3, 6, 7, 2], 0, 4), 1);
    }
}
