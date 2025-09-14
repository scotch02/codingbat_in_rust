// https://codingbat.com/prob/p142539
pub fn fizz_array3(start: i32, end: i32) -> Vec<i32> {
    if end < start {
        panic!("The end number must be greater or equal to the start number")
    }

    (start..end).collect()
}

// fn fizz_array3(start: i32, end: i32) -> Vec<i32> {
//     if end - start < 0 {
//         panic!("The end number must be greater or equal to the start number")
//     }
//
//     let mut result = Vec::with_capacity((end - start) as usize);
//     for i in start..end {
//         result.push(i);
//     }
//
//     result
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fizz_array3() {
        assert_eq!(fizz_array3(5, 10), vec![5, 6, 7, 8, 9]);
        assert_eq!(fizz_array3(11, 18), vec![11, 12, 13, 14, 15, 16, 17]);
        assert_eq!(fizz_array3(1, 3), vec![1, 2]);
        assert_eq!(fizz_array3(-1, 1), vec![-1, 0]);
        assert_eq!(fizz_array3(1, 1), vec![]);
    }

    #[test]
    #[should_panic]
    fn test_fizz_array3_panic() {
        fizz_array3(1, -1);
    }
}
