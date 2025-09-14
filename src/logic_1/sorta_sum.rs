// https://codingbat.com/prob/p183071
pub fn sorta_sum(a: i32, b: i32) -> i32 {
    let sum = a + b;

    match sum {
        10..=19 => 20, // If the sum is in the range 10 to 19, return 20
        _ => sum,      // Otherwise, return the sum itself
    }
}

// fn sorta_sum(a: i32, b: i32) -> i32 {
//     let sum = a + b;
//     if (10..=19).contains(&sum) { 20 } else { sum }
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sorta_sum() {
        assert_eq!(sorta_sum(3, 4), 7);
        assert_eq!(sorta_sum(9, 4), 20);
        assert_eq!(sorta_sum(10, 11), 21);
    }
}
