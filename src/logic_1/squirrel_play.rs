// https://codingbat.com/prob/p141061
pub fn squirrel_play(temp: i32, is_summer: bool) -> bool {
    (60..=if is_summer { 100 } else { 90 }).contains(&temp)
}

// fn squirrel_play(temp: i32, is_summer: bool) -> bool {
//     temp >= 60 && if is_summer { temp <= 100 } else { temp <= 90 }
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_squirrel_play() {
        assert_eq!(squirrel_play(70, false), true);
        assert_eq!(squirrel_play(95, false), false);
        assert_eq!(squirrel_play(95, true), true);
    }
}
