// https://codingbat.com/prob/p128270
pub fn front11(a: &[i32], b: &[i32]) -> Vec<i32> {
    let mut result: Vec<i32> = vec![];

    if let Some(&x) = a.first() {
        result.push(x);
    }

    if let Some(&x) = b.first() {
        result.push(x);
    }

    result
}

// fn front11(a: &[i32], b: &[i32]) -> Vec<i32> {
//     match (a.first(), b.first()) {
//         (Some(&a_first), Some(&b_first)) => vec!(a_first, b_first),
//         (Some(&first), _ ) | ( _, Some(&first)) => vec!(first),
//         (_, _) => vec!()
//     }
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_front11() {
        assert_eq!(front11(&[1, 2, 3], &[7, 9, 8]), vec![1, 7]);
        assert_eq!(front11(&[1], &[2]), vec![1, 2]);
        assert_eq!(front11(&[1, 7], &[]), vec![1]);
    }
}
