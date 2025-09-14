// https://codingbat.com/prob/p115233
pub fn without_doubles(die1: u32, die2: u32, no_doubles: bool) -> u32 {
    let die1_ = if no_doubles && die1 == die2 {
        match die1 {
            6 => 1,        // If 6 → becomes 1
            _ => die1 + 1, // Otherwise +1
        }
    } else {
        die1
    };

    die1_ + die2
}

// fn without_doubles(die1: u32, die2: u32, no_doubles: bool) -> u32 {
//     let mut die1_ = die1;
//
//     if no_doubles && die1_ == die2 {
//         if die1_ == 6 {
//             die1_ = 1
//         } else {
//             die1_ += 1
//         }
//     }
//
//     die1_ + die2
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_without_doubles() {
        assert_eq!(without_doubles(2, 3, true), 5);
        assert_eq!(without_doubles(3, 3, true), 7);
        assert_eq!(without_doubles(3, 3, false), 6);
    }
}
