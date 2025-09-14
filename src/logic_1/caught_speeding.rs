// https://codingbat.com/prob/p157733
pub fn caught_speeding(speed: i32, is_birthday: bool) -> i32 {
    // Determine limits depending on whether today is your birthday
    let (no_ticket_limit, small_ticket_limit) = if is_birthday {
        (65, 85) // For birthday
    } else {
        (60, 80) // Without birthday
    };

    // Apply rules to determine the fine
    if speed <= no_ticket_limit {
        0 // No fine
    } else if speed <= small_ticket_limit {
        1 // Small fine
    } else {
        2 // Large fine
    }
}

// fn caught_speeding(speed: i32, is_birthday: bool) -> i32 {
//     let no_ticket_upper_limit = if is_birthday { 65 } else { 60 };
//     let small_ticket_upper_limit = if is_birthday { 85 } else { 80 };
//
//     if speed <= no_ticket_upper_limit {
//         0
//     } else if speed <= small_ticket_upper_limit {
//         1
//     } else {
//         2
//     }
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_caught_speeding() {
        assert_eq!(caught_speeding(60, false), 0);
        assert_eq!(caught_speeding(65, false), 1);
        assert_eq!(caught_speeding(65, true), 0);
    }
}
