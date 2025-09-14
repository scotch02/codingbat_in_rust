// https://codingbat.com/prob/p101372
pub fn change_xy(s: &str) -> String {
    if s.is_empty() {
        return String::new();
    }

    let first_char = s.chars().next().unwrap(); // Take the first character
    let rest = &s[first_char.len_utf8()..]; // Truncate the string (UTF-8 correctly)

    let new_char = if first_char == 'x' { 'y' } else { first_char }; // Change 'x' to 'y'
    format!("{}{}", new_char, change_xy(rest)) // Concatenate character and recursive call
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_change_xy() {
        assert_eq!(change_xy("codex"), "codey");
        assert_eq!(change_xy("xxhixx"), "yyhiyy");
        assert_eq!(change_xy("xhixhix"), "yhiyhiy");
        assert_eq!(change_xy("👍cod👍ex"), "👍cod👍ey");
        assert_eq!(change_xy("x👍xhix👍x"), "y👍yhiy👍y");
        assert_eq!(change_xy("x👍hix👍hix"), "y👍hiy👍hiy");
    }
}
