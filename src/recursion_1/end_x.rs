// https://codingbat.com/prob/p105722
use std::str::Chars;

pub struct Accumulator {
    pub rem: String,
    pub x: String,
}

pub fn end_x_tail(acc: &mut Accumulator, chars: &mut Chars) {
    match chars.next() {
        Some('x') => acc.x.push('x'),
        Some(ch) => acc.rem.push(ch),
        _ => return,
    }

    end_x_tail(acc, chars)
}

pub fn end_x(s: &str) -> String {
    let mut chars = s.chars();

    let mut acc = Accumulator {
        rem: String::new(),
        x: String::new(),
    };

    end_x_tail(&mut acc, &mut chars);

    acc.rem + &acc.x
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_end_x() {
        assert_eq!(end_x("xxre"), "rexx");
        assert_eq!(end_x("xxhixx"), "hixxxx");
        assert_eq!(end_x("xhixhix"), "hihixxx");
        assert_eq!(end_x("x😃xr😃e"), "😃r😃exx");
        assert_eq!(end_x("x😃xhix😃x"), "😃hi😃xxxx");
    }
}
