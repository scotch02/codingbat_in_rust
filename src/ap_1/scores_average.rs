// https://codingbat.com/prob/p123837
pub fn average(arr: &[i32], start: usize, end: usize) -> i32 {
    let mut sum = 0;
    let mut count = 0;
    for item in arr.iter().take(end).skip(start) {
        sum += item;
        count += 1;
    }
    sum / count
}

pub fn scores_average(arr: &[i32]) -> i32 {
    let average1 = average(arr, 0, arr.len() / 2);
    let average2 = average(arr, arr.len() / 2, arr.len());
    average1.max(average2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_scores_average() {
        assert_eq!(scores_average(&[2, 2, 4, 4]), 4);
        assert_eq!(scores_average(&[4, 4, 4, 2, 2, 2]), 4);
        assert_eq!(scores_average(&[3, 4, 5, 1, 2, 3]), 4);
    }
}
