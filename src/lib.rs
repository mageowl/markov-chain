mod markov_chain;
mod tokens;

pub use {markov_chain::MarkovChain, tokens::Tokens};

pub fn make_model<const NGRAM: usize>(source: &str) -> Result<MarkovChain<'_, NGRAM>, String> {
    let tokens = Tokens::new(source);
    MarkovChain::new(tokens)
}
