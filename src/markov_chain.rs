use std::{collections::HashMap, hash::Hash};

use indexmap::IndexSet;
use rand::seq::IteratorRandom;

pub struct MarkovChain<'src, const NGRAM: usize> {
    vocab: Vocabulary<'src>,
    prob_tables: HashMap<[usize; NGRAM], ProbTable<usize>>,
    prev: [usize; NGRAM],
}

impl<'src, const NGRAM: usize> MarkovChain<'src, NGRAM> {
    pub fn new(mut tokens: impl Iterator<Item = &'src str>) -> Result<Self, String> {
        let mut prob_tables: HashMap<[usize; NGRAM], ProbTable<usize>> = HashMap::new();
        let mut vocab = Vocabulary::default();

        let mut prev: [usize; NGRAM] = [0; NGRAM];

        for i in 0..NGRAM {
            prev[i] = vocab.get_id(
                tokens
                    .next()
                    .ok_or_else(|| format!("Must have at least {NGRAM} words in input data."))?,
            );
        }

        for token in tokens {
            let id = vocab.get_id(token);
            let table = prob_tables.entry(prev).or_default();
            table.add(id);

            shift(&mut prev, id);
        }

        // for (ngram, table) in &prob_tables {
        //     let words = ngram
        //         .iter()
        //         .map(|id| vocab.get_token(*id).unwrap())
        //         .fold(String::new(), |a, b| a + b);
        //     println!("== {}", words.trim());

        //     for (word, prob) in &table.entries {
        //         let word = vocab.get_token(*word).unwrap().trim();
        //         println!("   ({prob}/{}) {word}", table.total);
        //     }
        // }

        Ok(Self {
            vocab,
            prev: prob_tables
                .keys()
                .choose(&mut rand::rng())
                .copied()
                .unwrap(),
            prob_tables,
        })
    }

    pub fn next(&mut self) -> Option<&'src str> {
        if let Some(table) = self.prob_tables.get(&self.prev) {
            let id = table.pick_random();
            shift(&mut self.prev, id);
            return self.vocab.get_token(id);
        } else {
            return None;
        }
    }

    pub fn generate(&mut self, len: usize) -> String {
        let mut output = String::new();

        for _ in 0..len {
            if let Some(str) = self.next() {
                output.push_str(str);
            } else {
                break;
            }
        }

        output
    }
    pub fn generate_until(&mut self, terminator: &str, allow_empty: bool) -> String {
        let mut output = String::new();

        if !allow_empty {
            let mut next = self.next();
            while next == Some(terminator) {
                next = self.next();
            }
            match next {
                None => return output,
                Some(str) => output.push_str(str),
            }
        }

        loop {
            if let Some(str) = self.next() {
                if str == terminator {
                    break;
                } else {
                    output.push_str(str);
                }
            } else {
                break;
            }
        }

        output
    }
}

#[derive(Default, Debug)]
struct Vocabulary<'src> {
    tokens: IndexSet<&'src str>,
}

impl<'src> Vocabulary<'src> {
    fn get_id(&mut self, token: &'src str) -> usize {
        if let Some(i) = self.tokens.get_index_of(token) {
            i
        } else {
            self.tokens.insert_full(token).0
        }
    }
    fn get_token(&self, index: usize) -> Option<&'src str> {
        self.tokens.get_index(index).copied()
    }
}

#[derive(Default, Debug)]
struct ProbTable<T: Eq + Hash + Copy> {
    total: usize,
    entries: HashMap<T, usize>,
}

impl<T: Eq + Hash + Copy> ProbTable<T> {
    fn add(&mut self, value: T) {
        self.entries
            .entry(value)
            .and_modify(|p| *p += 1)
            .or_insert(1);
        self.total += 1;
    }
    fn pick_random(&self) -> T {
        let x = rand::random_range(0..self.total);

        self.pick(x).unwrap()
    }
    fn pick(&self, mut x: usize) -> Option<T> {
        for (v, p) in self.entries.iter() {
            if x < *p {
                return Some(*v);
            }
            x -= *p;
        }

        None
    }
}

fn shift<T: Copy>(arr: &mut [T], item: T) {
    if arr.is_empty() {
        return;
    }

    for i in 0..arr.len() - 1 {
        arr[i] = arr[i + 1]
    }
    *arr.last_mut().unwrap() = item;
}
