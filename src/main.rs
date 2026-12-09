use itertools::Itertools;
use std::fs::File;
use std::io::{self, BufRead, BufReader, Write};
use tabled::builder::Builder;

// Designed to work with any ascii text file of newline-separated lowercase words
// Could be sped up by precomputing the text
// file's bitwise_letter_pool, but it's nice for it
// to work with any provided text file

struct RequiredLetters(String);
struct AvailableLetters(String);

fn get_input_letters() -> (RequiredLetters, AvailableLetters) {
    print!("Input letters that must be used: ");
    io::stdout().flush().expect("Failed to flush print");
    let mut required_letters = String::new();
    io::stdin()
        .read_line(&mut required_letters)
        .expect("Failed to read input");

    print!("Input letters that can be used: ");
    io::stdout().flush().expect("Failed to flush print");
    let mut available_letters = String::new();
    io::stdin()
        .read_line(&mut available_letters)
        .expect("Failed to read input");

    let required_letters = required_letters
        .trim()
        .to_lowercase()
        .chars()
        .unique()
        .collect();
    let available_letters = format!(
        "{}{}",
        available_letters.trim().to_lowercase(),
        required_letters
    )
    .chars()
    .unique()
    .collect();

    (
        RequiredLetters(required_letters),
        AvailableLetters(available_letters),
    )
}

// abcdefghijklmnopqrstuvwxyz
/// Generates a u32 with each of the first 26 bits corresponding to a letter
fn compute_bitwise_letter_pool(word: &str) -> u32 {
    let mut bitwise_letter_pool: u32 = 0b0;
    for &byte in word.as_bytes() {
        if (b'a'..=b'z').contains(&byte) {
            let shift = 25 - (byte - b'a') as u32;
            bitwise_letter_pool |= 1 << shift;
        }
    }
    bitwise_letter_pool
}

fn calculate_word_score(word: &str, bitwise_can_use: u32) -> usize {
    let word = word.trim();
    if word.len() <= 3 {
        return 0;
    }
    if word.len() == 4 {
        return 1;
    }
    let bitwise_pool = compute_bitwise_letter_pool(word);
    let mut score = word.len();
    // A pangram uses every single letter in the available pool!
    if bitwise_pool == bitwise_can_use {
        score += 7; // Standard Spelling Bee pangram bonus
    }

    score
}

fn go_through_text_file(
    file_path: &str,
    requied_letters: &String,
    avialable_letters: &String,
) -> io::Result<Vec<String>> {
    let file = File::open(file_path)?;
    let mut buf_reader = BufReader::new(file);

    let mut line = String::new();

    let bitwise_required = compute_bitwise_letter_pool(&requied_letters);
    let bitwise_available = compute_bitwise_letter_pool(&avialable_letters);
    let not_bitwise_can_use = !bitwise_available; // instead of doing this inside the loop

    let mut suitable_words: Vec<String> = Vec::new();

    while buf_reader.read_line(&mut line)? != 0 {
        let bitwise_letter_pool = compute_bitwise_letter_pool(&line);
        // all must-use letters are present
        // no letters that can't be used are present
        if (bitwise_letter_pool & bitwise_required == bitwise_required)
            && (bitwise_letter_pool & not_bitwise_can_use == 0 && line.trim().len() > 3)
        {
            suitable_words.push(std::mem::take(&mut line));
        }
        line.clear();
    }

    Ok(suitable_words)
}

fn main() {
    let (RequiredLetters(required_letters), AvailableLetters(available_letters)) =
        get_input_letters();
    println!();
    println!("Must use: {}", required_letters);
    println!("Can Use: {}", available_letters);
    println!();

    let file_path: &str = "THIS IS WHERE YOU PUT THE PATH TO THE WORD LIST YOU WANT";
    let mut suitable_words =
        go_through_text_file(file_path, &required_letters, &available_letters).unwrap();

    let bitwise_available = compute_bitwise_letter_pool(&available_letters);
    suitable_words.sort_unstable_by(|a, b| {
        let score_a = calculate_word_score(a.trim(), bitwise_available);
        let score_b = calculate_word_score(b.trim(), bitwise_available);

        std::cmp::Reverse(score_a)
            .cmp(&std::cmp::Reverse(score_b))
            .then_with(|| a.cmp(b))
    });

    let mut formatted_words: Vec<String> = suitable_words
        .clone()
        .into_iter()
        .map(|word| {
            let score = calculate_word_score(&word.trim(), bitwise_available);
            format!("{} ({})", word.trim(), score)
        })
        .collect();

    let num_columns = 6;
    let total_words = formatted_words.len();
    let num_rows = (total_words + num_columns - 1) / num_columns;

    formatted_words.resize(num_rows * num_columns, String::new());

    let columns: Vec<&[String]> = formatted_words.chunks(num_rows).collect();
    let rows: Vec<Vec<String>> = (0..num_rows)
        .map(|r| columns.iter().map(|col| col[r].clone()).collect())
        .collect();

    let mut table = Builder::from_iter(rows).build();
    table.with(tabled::settings::Style::blank());

    println!("{}", table);
    println!();
    let total_score: usize = suitable_words
        .iter()
        .map(|word| calculate_word_score(word.trim(), bitwise_available))
        .sum();
    println!("Total score ({})", total_score);
}

/*
#[allow(unused)]
fn is_valid_word(word: &&str) -> bool {
    if !word.is_ascii() {
        return false;
    }
    if word.len() <= 3 {
        return false;
    }
    if word.chars().unique().collect::<String>().len() > 7 {
        return false;
    }
    true
}
#[allow(unused)]
fn output_parsed_txt() {
    let mut file = File::create("filtered_wordlist.txt").unwrap();
    let words = include_str!("./word_lists/wordlist.txt");
    words
        .lines()
        .filter(|word| is_valid_word(word))
        .for_each(|word| writeln!(file, "{}", word).unwrap());
}

    fn go_through_text_file(
        file_path: &str,
        must_use_letters: String,
        can_use_letters: String,
    ) -> io::Result<()> {
        let file = File::open(file_path)?;
        let mut buf_reader = BufReader::new(file);

        let mut line = String::new();

        let bitwise_must_use = compute_bitwise_letter_pool(&must_use_letters);
        let bitwise_can_use = compute_bitwise_letter_pool(&can_use_letters);
        let not_bitwise_can_use = !bitwise_can_use; // pre-compute instead of doing it in the loop

        let mut suitable_words: Vec<String> = Vec::new();

        while buf_reader.read_line(&mut line)? != 0 {
            let bitwise_letter_pool = compute_bitwise_letter_pool(&line);
            // all must-use letters are present
            // no letters that can't be used are present
            if (bitwise_letter_pool & bitwise_must_use == bitwise_must_use)
                && (bitwise_letter_pool & not_bitwise_can_use == 0)
            {
                suitable_words.push(line.clone());
            }
            line.clear();
        }

        suitable_words.sort_by_key(|b| std::cmp::Reverse(b.len()));
        // suitable_words.sort_by(|a, b| b.len().cmp(&a.len()));

        println!();
        for word in suitable_words {
            println!("{}", word.trim())
        }
        Ok(())
    }

    let file_path: &str = "words_shorter_list.txt";
    go_through_text_file(file_path, must_use_letters, can_use_letters);
}

// You'd think this'd be the fastest way to do this.
fn compute_bitwise_letter_pool(word: &str) -> u32 {
    // u32 > 26 letters
    let mut bitwise_letter_pool: u32 = 0b0;
    for letter in word.chars() {
        match letter {
            //                              abcdefghijklmnopqrstuvwxyz
            'a' => bitwise_letter_pool |= 0b10000000000000000000000000,
            'b' => bitwise_letter_pool |= 0b01000000000000000000000000,
            'c' => bitwise_letter_pool |= 0b00100000000000000000000000,
            'd' => bitwise_letter_pool |= 0b00010000000000000000000000,
            'e' => bitwise_letter_pool |= 0b00001000000000000000000000,
            'f' => bitwise_letter_pool |= 0b00000100000000000000000000,
            'g' => bitwise_letter_pool |= 0b00000010000000000000000000,
            'h' => bitwise_letter_pool |= 0b00000001000000000000000000,
            'i' => bitwise_letter_pool |= 0b00000000100000000000000000,
            'j' => bitwise_letter_pool |= 0b00000000010000000000000000,
            'k' => bitwise_letter_pool |= 0b00000000001000000000000000,
            'l' => bitwise_letter_pool |= 0b00000000000100000000000000,
            'm' => bitwise_letter_pool |= 0b00000000000010000000000000,
            'n' => bitwise_letter_pool |= 0b00000000000001000000000000,
            'o' => bitwise_letter_pool |= 0b00000000000000100000000000,
            'p' => bitwise_letter_pool |= 0b00000000000000010000000000,
            'q' => bitwise_letter_pool |= 0b00000000000000001000000000,
            'r' => bitwise_letter_pool |= 0b00000000000000000100000000,
            's' => bitwise_letter_pool |= 0b00000000000000000010000000,
            't' => bitwise_letter_pool |= 0b00000000000000000001000000,
            'u' => bitwise_letter_pool |= 0b00000000000000000000100000,
            'v' => bitwise_letter_pool |= 0b00000000000000000000010000,
            'w' => bitwise_letter_pool |= 0b00000000000000000000001000,
            'x' => bitwise_letter_pool |= 0b00000000000000000000000100,
            'y' => bitwise_letter_pool |= 0b00000000000000000000000010,
            'z' => bitwise_letter_pool |= 0b00000000000000000000000001,
            _ => (),
        }
    }
    bitwise_letter_pool
}
*/
