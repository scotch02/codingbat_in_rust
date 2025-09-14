// https://codingbat.com/prob/p108997
pub fn array6_<I>(mut iter: I) -> bool
where
    I: Iterator<Item = i32>,
{
    match iter.next() {
        Some(6) => true,
        Some(_) => array6_(iter),
        None => false,
    }
}

pub fn array6(nums: &[i32], i: usize) -> bool {
    array6_(nums[i..].iter().copied()) // .copied() makes Iterator<Item = i32>
}

// fn array6_<'a>(mut iter: impl Iterator<Item = &'a i32>) -> bool {
//     match iter.next() {
//         Some(6) => true,
//         Some(_) => array6_(iter),
//         _ => false
//     }
// }
//
// fn array6(nums: &[i32], i: usize) -> bool {
//     //let iter = nums.iter().skip(i);
//     let iter = nums[i..].iter();
//     array6_(iter)
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_array6() {
        assert_eq!(array6(&[1, 6, 4], 0), true);
        assert_eq!(array6(&[1, 4], 0), false);
        assert_eq!(array6(&[6], 0), true);
    }
}
