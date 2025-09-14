// https://codingbat.com/prob/p110973
pub fn answer_cell(is_morning: bool, is_mom: bool, is_asleep: bool) -> bool {
    !is_asleep && (!is_morning || is_mom)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_answer_cell() {
        assert_eq!(answer_cell(false, false, false), true);
        assert_eq!(answer_cell(false, false, true), false);
        assert_eq!(answer_cell(true, false, false), false);
    }
}
