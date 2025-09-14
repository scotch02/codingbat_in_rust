// https://codingbat.com/prob/p178728
pub fn teen_sum(a: u32, b: u32) -> u32 {
    if (13..=19).contains(&a) || (13..=19).contains(&b) {
        19
    } else {
        a + b
    }
}

// fn teen_sum(a: u32, b: u32) -> u32 {
//     match (13..=19).contains(&a) || (13..=19).contains(&b) {
//         true => 19,
//         false => a + b,
//     }
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_teen_sum() {
        assert_eq!(teen_sum(3, 4), 7);
        assert_eq!(teen_sum(10, 13), 19);
        assert_eq!(teen_sum(13, 2), 19);
    }
}
