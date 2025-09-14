// https://codingbat.com/prob/p139150
pub fn merge_two<'a>(a: &'a [&'a str], b: &'a [&'a str], n: usize) -> Vec<&'a str> {
    let mut result = Vec::with_capacity(n);

    let mut a_idx = 0;
    let mut b_idx = 0;

    while result.len() < n && a_idx < a.len() && b_idx < b.len() {
        if a[a_idx] < b[b_idx] {
            result.push(a[a_idx]);
            a_idx += 1;
        } else if a[a_idx] > b[b_idx] {
            result.push(b[b_idx]);
            b_idx += 1;
        } else {
            result.push(a[a_idx]);
            a_idx += 1;
            b_idx += 1;
        }
    }

    match (result.len() < n, a_idx < a.len(), b_idx < b.len()) {
        (false, _, _) => {}
        (true, false, true) => {
            while result.len() < n && b_idx < b.len() {
                result.push(b[b_idx]);
                b_idx += 1;
            }
        }
        (true, true, false) => {
            while result.len() < n && a_idx < a.len() {
                result.push(a[a_idx]);
                a_idx += 1;
            }
        }
        _ => unreachable!(),
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_merge_two() {
        assert_eq!(
            merge_two(&["a", "c", "z"], &["b", "f", "z"], 3),
            vec!["a", "b", "c"]
        );
        assert_eq!(
            merge_two(&["a", "c", "z"], &["c", "f", "z"], 3),
            vec!["a", "c", "f"]
        );
        assert_eq!(
            merge_two(&["f", "g", "z"], &["c", "f", "g"], 3),
            vec!["c", "f", "g"]
        );
    }
}
