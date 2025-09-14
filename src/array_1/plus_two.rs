// https://codingbat.com/prob/p180840
pub fn plus_two(a: [i32; 2], b: [i32; 2]) -> [i32; 4] {
    [a[0], a[1], b[0], b[1]]
}

// fn plus_two(a: &[i32], b: &[i32]) -> Vec<i32> {
//     let mut result = Vec::with_capacity(a.len() + b.len());
//     result.extend_from_slice(a);
//     result.extend_from_slice(b);
//     result
// }
//
// fn plus_two(a: &[i32], b: &[i32]) -> Vec<i32> {
//     [a, b].concat()
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_plus_two() {
        assert_eq!(plus_two([1, 2], [3, 4]), [1, 2, 3, 4]);
        assert_eq!(plus_two([4, 4], [2, 2]), [4, 4, 2, 2]);
        assert_eq!(plus_two([9, 2], [3, 4]), [9, 2, 3, 4]);
    }
}
