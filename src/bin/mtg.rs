use std::{env, fs};

use markov_chains::MarkovChain;

fn main() {
    let Some(num_cards) = env::args().skip(1).next() else {
        eprintln!("Input the number of cards.");
        return;
    };
    let Ok(num_cards) = num_cards.parse() else {
        eprintln!("Invalid number of cards.");
        return;
    };

    let oracle_model = fs::read_to_string("./mtg/oracle.txt").unwrap();
    let mut oracle_model = markov_chains::make_model::<2>(&oracle_model).unwrap();
    let costs_model = fs::read_to_string("./mtg/costs.txt").unwrap();
    let mut costs_model = markov_chains::make_model::<2>(&costs_model).unwrap();
    let types_model = fs::read_to_string("./mtg/types.txt").unwrap();
    let mut types_model = markov_chains::make_model::<2>(&types_model).unwrap();

    for _ in 0usize..num_cards {
        gen_card(&mut oracle_model, &mut costs_model, &mut types_model);
    }
}

fn gen_card(
    oracle_model: &mut MarkovChain<2>,
    costs_model: &mut MarkovChain<2>,
    types_model: &mut MarkovChain<2>,
) {
    let mana_cost = costs_model.generate_until("{%end%}", false);
    let card_type = types_model.generate_until("{%end%}", false);
    let oracle_text = oracle_model.generate_until("{%end%}", true);
    println!("---");
    println!("{}", mana_cost.trim());
    println!("{}\n", card_type.trim());
    println!("{}", oracle_text.trim());

    if card_type.contains("Creature") {
        println!("{}/{}", rand::random_range(0..8), rand::random_range(1..8))
    }

    println!("---");
}
