// https://codingbat.com/prob/p136417
use std::error::Error;
use std::fmt;

#[derive(Debug)]
pub enum PrefixError {
    InvalidN,
}

impl fmt::Display for PrefixError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PrefixError::InvalidN => write!(f, "Invalid value of n"),
        }
    }
}

impl Error for PrefixError {}

pub fn prefix_again(s: &str, n: usize) -> Result<bool, PrefixError> {
    if n == 0 {
        return Err(PrefixError::InvalidN);
    }

    if let Some((end_idx, _)) = s.char_indices().nth(n) {
        let prefix = &s[..end_idx];
        let rest = &s[end_idx..];
        Ok(rest.contains(prefix))
    } else {
        Err(PrefixError::InvalidN)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_prefix_again() -> Result<(), PrefixError> {
        assert_eq!(prefix_again("abXYabc", 1)?, true);
        assert_eq!(prefix_again("abXYabc", 2)?, true);
        assert_eq!(prefix_again("abXYabc", 3)?, false);
        assert_eq!(prefix_again("a💡💡Ya💡c", 2)?, true);
        Ok(())
    }
}
