use std::env;
use std::process;

use rand::seq::SliceRandom;

fn generate_word() -> String {
    // This function generates a random "bogus Greek" word following a consonant+vowel+consonant+ending_vowel pattern.

    // Consonant phonemes
    // let consonants: [&str; 38] = [
    //     "b", "c", "d", "f", "g", "h", "j", "k", "l", "m", "n", "p", "r", "s",
    //     "t", "v", "w", "x", "y", "z", "ch", "cl", "cr", "dj", "dr", "fl", "fr",
    //     "gl", "gr", "ph", "pl", "pr", "sh", "st", "th", "tr", "vr", "wh"
    // ];
    let consonants= [
        "b", "d", "g", "k", "l", "m", "n", "p", "r", "s",
        "t", "v", "w", "x", "y", "z", "dr",
        "gl", "gr", "ph", "pl", "pr", "th", "tr"
    ];
    // Vowel phonemes
    let vowels: [&str; 6] = ["a", "e", "i", "o", "u", "y"];
    // Ending vowels
    let ending_vowels: [&str; 4]= ["a", "i", "o", "u"];

    // Generate a random word from consonant+vowel+consonant+ending_vowel pattern
    let mut rng = rand::thread_rng();
    let c1 = consonants.choose(&mut rng).unwrap();
    let v = vowels.choose(&mut rng).unwrap();
    let c2 = consonants.choose(&mut rng).unwrap();
    let ev = ending_vowels.choose(&mut rng).unwrap();
    
    // Create the word.
    return format!("{}{}{}{}", c1, v, c2, ev)
}

fn parse_word_count(mut args: impl Iterator<Item = String>) -> Result<usize, String> {
    // Parse the word count from the command-line arguments. If no argument is provided, default to 1.

    let Some(count) = args.next() else {
        return Ok(1);
    };

    if args.next().is_some() {
        return Err("expected at most one positional argument".to_string());
    }

    count
        .parse()
        .map_err(|_| "word count must be a non-negative integer".to_string())
} 

fn print_help() {
    println!("Usage: bogreek [COUNT]");
    println!("");
    println!("Generate random bogus Greek words.");
    println!("");
    println!("Arguments:");
    println!("  [COUNT]  Number of words to generate (default: 1)");
    println!("");
    println!("Options:");
    println!("  -h, --help     Print help");
    println!("  -V, --version  Print version");
}

fn main() {
    // Skip the first argument (program name) and collect the rest into a vector.
    let args = env::args().skip(1).collect::<Vec<_>>();

    // Handle flags for help and version before parsing the word count.
    match args.as_slice() {
        [flag] if flag == "-h" || flag == "--help" => {
            print_help();
            return;
        }
        [flag] if flag == "-V" || flag == "--version" => {
            println!(
                "{} {}",
                env!("CARGO_PKG_NAME"),
                env!("CARGO_PKG_VERSION")
            );
            return;
        }
        _ => {}
    }

    // Parse the word count from the remaining arguments.
    let count = match parse_word_count(args.into_iter()) {
        Ok(count) => count,
        Err(error) => {
            eprintln!("Error: {error}\nUsage: bogreek [COUNT]");
            process::exit(2);
        }
    };

    // Generate and print the requested number of words.
    for _ in 0..count {

        // Print the word with the first letter capitalized.
        println!("{}", {
            let word = generate_word();
            let mut chars = word.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => word,
            }
        });
    }
}
