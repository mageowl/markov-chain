use std::{env, fs, process::ExitCode};

use markov_chains::{MarkovChain, Tokens};

fn main() -> ExitCode {
    let mut args = env::args().skip(1);

    let Some(input) = args.next() else {
        eprintln!("Input a file to use as input.");
        return ExitCode::FAILURE;
    };
    let input = fs::read_to_string(input)
        .expect("failed to open file")
        .replace("\n", " ");

    let tokens = Tokens::new(&input);
    let mut model = match MarkovChain::<2>::new(tokens) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };

    let Some(len) = args.next() else {
        eprintln!("Input a number to use as output length.");
        return ExitCode::FAILURE;
    };
    let Ok(len) = len.parse() else {
        eprintln!("Invalid length {len}");
        return ExitCode::FAILURE;
    };

    println!("{}", model.generate(len));

    ExitCode::SUCCESS
}
