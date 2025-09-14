// https://codingbat.com/prob/p184030
pub fn make_out_word(out: &str, word: &str) -> String {
    // let len = out.len();
    // format!("{}{}{}",&out[..len/2], word, &out[len/2..])

    let (start, end) = out.split_at(out.len() / 2);
    format!("{start}{word}{end}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_make_out_word() {
        assert_eq!(make_out_word("<<>>", "Yay"), "<<Yay>>");
        assert_eq!(make_out_word("<<>>", "WooHoo"), "<<WooHoo>>");
        assert_eq!(make_out_word("[[]]", "word"), "[[word]]");
    }
}
