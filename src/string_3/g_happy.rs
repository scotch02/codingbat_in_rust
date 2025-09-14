// https://codingbat.com/prob/p198664
pub fn g_happy(s: &str) -> bool {
    let mut chars = s.chars();
    let mut w = [chars.next(), chars.next(), chars.next()];

    while let [Some(ch1), Some(ch2), Some(ch3)] = w {
        match [ch1, ch2, ch3] {
            ['g', 'g', _] | [_, 'g', 'g'] => {}
            [_, 'g', _] => return false,
            _ => {}
        }

        w = [w[1], w[2], chars.next()];
    }

    match w {
        [Some(ch1), Some(ch2), None] => {
            if (ch1 == 'g' && ch2 != 'g') || (ch1 != 'g' && ch2 == 'g') {
                return false;
            }
        }
        [Some(ch), None, None] => {
            if ch == 'g' {
                return false;
            }
        }
        _ => {}
    }

    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_g_happy() {
        assert_eq!(g_happy("xxggxx"), true);
        assert_eq!(g_happy("xxgxx"), false);
        assert_eq!(g_happy("xxggyygxx"), false);
    }
}
