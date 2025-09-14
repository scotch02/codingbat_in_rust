// https://codingbat.com/prob/p159772
pub fn xyz_middle(s: &str) -> bool {
    let mut chars = s.chars();

    let mut trap_jaws = [None, chars.next(), None, None, chars.next_back(), None];

    loop {
        trap_jaws[2] = chars.next();
        trap_jaws[3] = chars.next_back();

        match trap_jaws {
            // caught, for even number of characters
            [Some('x'), Some('y'), None, None, Some('z'), _] => return true,
            [_, Some('x'), None, None, Some('y'), Some('z')] => return true,
            // caught, for odd number of characters
            [_, Some('x'), Some('y'), None, Some('z'), _] => return true,
            // didn't catch
            [_, _, None, None, _, _] => return false,
            [_, _, _, None, _, _] => return false,
            // continue, NOP
            _ => {}
        }

        trap_jaws[0] = trap_jaws[1];
        trap_jaws[5] = trap_jaws[4];

        trap_jaws[1] = trap_jaws[2];
        trap_jaws[4] = trap_jaws[3];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_xyz_middle() {
        assert_eq!(xyz_middle("AAxyzBB"), true);
        assert_eq!(xyz_middle("AxyzBB"), true);
        assert_eq!(xyz_middle("AxyzBBB"), false);
        assert_eq!(xyz_middle("💡💡xyzBB"), true);
        assert_eq!(xyz_middle("💡xyz💡"), true);
        assert_eq!(xyz_middle("💡xyz💡💡"), true);
    }
}
