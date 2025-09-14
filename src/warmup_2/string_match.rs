// https://codingbat.com/prob/p198640
use std::iter::zip;

pub fn string_match<T: AsRef<str>>(s1: T, s2: T) -> usize {
    let mut zipped = zip(s1.as_ref().chars(), s2.as_ref().chars());
    let mut count = 0;

    let mut window = [zipped.next(), zipped.next()];

    while let [Some(first), Some(second)] = window {
        if first.0 == first.1 && second.0 == second.1 {
            count += 1;
        }

        window = [window[1], zipped.next()];
    }

    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_string_match() {
        assert_eq!(string_match("xxcaazz", "xxbaaz"), 3);
        assert_eq!(string_match("abc", "abc"), 2);
        assert_eq!(string_match("abc", "axc"), 0);
    }
}
