// https://codingbat.com/prob/p161124
/// Count recursively the total number of "abc" and "aba" substrings that appear in the given string.
use std::collections::VecDeque;
use std::str::Chars;

pub struct FixedQueue<T> {
    queue: VecDeque<T>,
    max_size: usize,
}

impl<T: std::clone::Clone> FixedQueue<T> {
    pub fn new(max_size: usize) -> Self {
        FixedQueue {
            queue: VecDeque::with_capacity(max_size),
            max_size,
        }
    }

    pub fn push(&mut self, item: T) {
        if self.queue.len() == self.max_size {
            self.queue.pop_front(); // Remove the oldest element
        }
        self.queue.push_back(item);
    }

    pub fn get(&self) -> Vec<T> {
        self.queue.iter().cloned().collect()
    }
}

pub fn count_abc_tail(
    result: usize,
    chars: &mut Chars,
    buf: &mut FixedQueue<Option<char>>,
) -> usize {
    let buffered = buf.get();

    if buffered.iter().any(|x| x.is_none()) {
        return result;
    }

    let mut new_result = result;

    if buffered[0] == Some('a')
        && buffered[1] == Some('b')
        && (buffered[2] == Some('c') || buffered[2] == Some('a'))
    {
        new_result += 1;
    }

    buf.push(chars.next());
    count_abc_tail(new_result, chars, buf)
}

pub fn count_abc(s: &str) -> usize {
    let mut chars = s.chars();

    let mut buf = FixedQueue::<Option<char>>::new(3);
    buf.push(chars.next());
    buf.push(chars.next());
    buf.push(chars.next());

    count_abc_tail(0, &mut chars, &mut buf)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_count_abc() {
        assert_eq!(count_abc("abc"), 1);
        assert_eq!(count_abc("abcxxabc"), 2);
        assert_eq!(count_abc("abaxxaba"), 2);
        assert_eq!(count_abc("😃abc"), 1);
        assert_eq!(count_abc("abc😃xx😃abc"), 2);
        assert_eq!(count_abc("😃abaxx😃aba"), 2);
    }
}
