// https://codingbat.com/prob/p183649
pub fn bunny_ears(n: u32) -> u32 {
    // Base case: if there are no bunnies, there are no ears
    if n == 0 {
        0
    } else {
        // Recursive case: each bunny has 2 ears, add 2 and call the function for the remaining bunnies
        2 + bunny_ears(n - 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bunny_ears() {
        assert_eq!(bunny_ears(0), 0);
        assert_eq!(bunny_ears(1), 2);
        assert_eq!(bunny_ears(2), 4);
        assert_eq!(bunny_ears(5), 10);
    }
}
