// https://codingbat.com/prob/p111624
pub fn cat_dog(s: &str) -> bool {
    let cat = b"cat";
    let dog = b"dog";
    let len = 3;

    assert_eq!(cat.len(), len);
    assert_eq!(dog.len(), len);

    let mut cat_count = 0;
    let mut dog_count = 0;
    s.as_bytes().windows(len).for_each(|w| {
        if w == cat {
            cat_count += 1;
        } else if w == dog {
            dog_count += 1;
        }
    });

    cat_count == dog_count
}

// fn cat_dog(s: &str) -> bool {
//     let cat_count = s.match_indices("cat").count();
//     let dog_count = s.match_indices("dog").count();
//     cat_count == dog_count
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cat_dog() {
        assert_eq!(cat_dog("catdog"), true);
        assert_eq!(cat_dog("catcat"), false);
        assert_eq!(cat_dog("1cat1cadodog"), true);
    }
}
