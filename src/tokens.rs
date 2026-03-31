use std::{iter::Peekable, ops::Index, str::CharIndices};

pub struct Tokens<'src> {
    source: &'src str,
    chars: Peekable<CharIndices<'src>>,
}

impl<'src> Tokens<'src> {
    pub fn new(source: &'src str) -> Self {
        Self {
            source,
            chars: source.char_indices().peekable(),
        }
    }

    const PUNCTUATION: &'static str = ".,;:!?()&*\"'’‘”“";
    const PUNCTUATION_START: &'static str = "{[";
    const PUNCTUATION_END: &'static str = "]}";
}

impl<'src> Iterator for Tokens<'src> {
    type Item = &'src str;

    fn next(&mut self) -> Option<Self::Item> {
        // while self.chars.next_if(|(_, c)| c.is_whitespace()).is_some() {}

        let (start, ch) = self.chars.next()?;
        let mut end_punct = None;
        if Self::PUNCTUATION.contains(ch) {
            let Some((end, _)) = self.chars.peek() else {
                return Some(&self.source[start..]);
            };
            return Some(&self.source[start..*end]);
        } else if let Some(i) = Self::PUNCTUATION_START.find(ch) {
            end_punct = Self::PUNCTUATION_END.chars().nth(i);
        }

        let end = loop {
            if let Some((i, ch)) = self.chars.peek() {
                if ch.is_whitespace()
                    || Self::PUNCTUATION.contains(*ch)
                    || Self::PUNCTUATION_START.contains(*ch)
                {
                    break *i;
                }
            } else {
                return Some(&self.source[start..]);
            }

            let Some((i, ch)) = self.chars.next() else {
                unreachable!();
            };
            if end_punct == Some(ch) {
                break i + 1;
            }
        };

        Some(&self.source[start..end])
    }
}
