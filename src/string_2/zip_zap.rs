// https://codingbat.com/prob/p180759
pub fn zip_zap(s: &str) -> String {
    let mut result = String::with_capacity(s.len());

    let mut chars = s.chars();

    let mut sliding_window = [None, None, chars.next()];

    if let Some(ch) = sliding_window[2] {
        result.push(ch);
    }

    for ch in chars {
        sliding_window[0] = sliding_window[1];
        sliding_window[1] = sliding_window[2];
        sliding_window[2] = Some(ch);

        match sliding_window {
            [Some('z'), Some(_), Some('p')] => {}
            [Some(_), Some(ch), Some(_)] => {
                result.push(ch);
            }
            _ => {}
        }
    }

    if let Some(ch) = sliding_window[2] {
        result.push(ch);
    }

    result.shrink_to_fit();
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_zip_zap() {
        assert_eq!(zip_zap("zipXzap"), "zpXzp");
        assert_eq!(zip_zap("zopzop"), "zpzp");
        assert_eq!(zip_zap("zzzopzop"), "zzzpzp");
    }
}
