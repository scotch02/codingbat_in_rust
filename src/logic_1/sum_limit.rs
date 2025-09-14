// https://codingbat.com/prob/p118077
pub fn num_digits(n: u32) -> u32 {
    if n == 0 {
        1
    } else {
        (n as f64).log(10.0).floor() as u32 + 1
    }
}

pub fn sum_limit(a: u32, b: u32) -> u32 {
    let sum = a + b;
    if num_digits(sum) > num_digits(a) {
        a
    } else {
        sum
    }
}

// fn sum_limit(a: u32, b: u32) -> u32 {
//     let sum = a + b;
//     if sum.to_string().len() > a.to_string().len() {
//         a
//     } else {
//         sum
//     }
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sum_limit() {
        assert_eq!(sum_limit(2, 3), 5);
        assert_eq!(sum_limit(8, 3), 8);
        assert_eq!(sum_limit(8, 1), 9);
    }
}
