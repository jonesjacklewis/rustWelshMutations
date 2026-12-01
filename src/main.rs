use clap::{Parser, ValueEnum};

#[derive(Parser)]
#[command(version, about = "Apply Welsh initial-consonant mutations")]
struct Cli {
    /// Which mutation to apply
    mutation: Mutation,
    /// The word to mutate
    word: String,
}

#[derive(Clone, ValueEnum)]
enum Mutation {
    Meddal,
    Trwynol,
    Llaes,
}

fn main() {
    let cli = Cli::parse();
    let result = match cli.mutation {
        Mutation::Meddal => treiglad::soft(&cli.word),
        Mutation::Trwynol => treiglad::nasal(&cli.word),
        Mutation::Llaes => treiglad::aspirate(&cli.word),
    };
    println!("{result}");
}
