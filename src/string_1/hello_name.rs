// https://codingbat.com/prob/p171896
pub fn hello_name(name: &str) -> String {
    format!("Hello {name}!")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hello_name() {
        assert_eq!(hello_name("Bob"), "Hello Bob!");
        assert_eq!(hello_name("Alice"), "Hello Alice!");
        assert_eq!(hello_name("X"), "Hello X!");
    }
}
