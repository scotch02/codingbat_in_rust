// https://codingbat.com/prob/p134022
pub fn linear_in<T1: AsRef<[i32]>, T2: AsRef<[i32]>>(outer: T1, inner: T2) -> bool {
    let outer = outer.as_ref();
    let inner = inner.as_ref();

    let mut i = 0;
    let mut j = 0;

    while i < outer.len() && j < inner.len() {
        if outer[i] == inner[j] {
            j += 1;
        }
        i += 1;
    }

    j == inner.len()
}

// my
// fn linear_in<T1: AsRef<[i32]>, T2: AsRef<[i32]>>(outer: T1, inner: T2) -> bool {
//     let outer = outer.as_ref();
//     let inner = inner.as_ref();
//
//     let mut i = 0;
//
//     for &outer_item in outer {
//         if outer_item == inner[i] {
//             i += 1;
//             if i == inner.len() {
//                 return true;
//             }
//         }
//     }
//
//     false
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_linear_in() {
        assert_eq!(linear_in([1, 2, 4, 6], [2, 4]), true);
        assert_eq!(linear_in([1, 2, 4, 6], [2, 3, 4]), false);
        assert_eq!(linear_in([1, 2, 4, 4, 6], [2, 4]), true);
        assert_eq!(linear_in([1, 2, 3, 4, 5], [3, 4]), true);
        assert_eq!(linear_in([1, 2, 2, 3, 4], [2, 3]), true);
        assert_eq!(linear_in([1, 2, 3, 5], [2, 4]), false);
    }
}
