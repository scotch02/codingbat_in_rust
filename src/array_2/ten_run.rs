// https://codingbat.com/prob/p199484
pub fn ten_run<T: AsMut<[i32]>>(mut nums: T) -> T {
    let mut ten_run = None;
    for n in nums.as_mut() {
        if *n % 10 == 0 {
            ten_run = Some(*n);
        } else if ten_run.is_some() {
            *n = ten_run.unwrap();
        }
    }
    nums
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ten_run() {
        assert_eq!(ten_run([2, 10, 3, 4, 20, 5]), [2, 10, 10, 10, 20, 20]);
        assert_eq!(ten_run([10, 1, 20, 2]), [10, 10, 20, 20]);
        assert_eq!(ten_run(vec![10, 1, 9, 20]), vec![10, 10, 10, 20]);
    }
}
