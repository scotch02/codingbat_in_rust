// https://codingbat.com/prob/p121596
pub fn alt_pairs<T: AsRef<str>>(s: T) -> String {
    s.as_ref()
        .chars()
        .enumerate()
        .filter_map(|(idx, ch)| match idx % 4 {
            0 | 1 => Some(ch),
            _ => None,
        })
        .collect()
}

// fn alt_pairs<T: AsRef<str>>(s: T) -> String {
//     let s = s.as_ref();
//
//     let expected = zip((0..).step_by(4), (1..).step_by(4)).flat_map(|(x, y)| [x, y])
//         .take(s.len())
//         .collect::<HashSet<_>>();
//
//     s.chars().enumerate()
//         .filter_map(|(idx, ch)| {
//             if expected.contains(&idx) {
//                 Some(ch)
//             } else {
//                 None
//             }
//         })
//         .collect()
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_alt_pairs() {
        assert_eq!(alt_pairs("kitten"), "kien");
        assert_eq!(alt_pairs("Chocolate"), "Chole");
        assert_eq!(alt_pairs("CodingHorror"), "Congrr");
    }
}
