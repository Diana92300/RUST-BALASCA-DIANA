use std::collections::HashMap;
use std::fs;
use std::io;

fn read_file(filename: &str) -> io::Result<String> {
    fs::read_to_string(filename)
}

fn process_words(contents: &str) -> Vec<(String, usize)> {
    let mut word_map = HashMap::new();

    for word in contents
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
    {
        let word = word.to_lowercase();
        word_map.entry(word).and_modify(|e| *e += 1).or_insert(1);
    }

    word_map.into_iter().collect()
}

fn print_word_counts(word_counts: Vec<(String, usize)>) {
    let mut sorted_word_counts = word_counts;
    sorted_word_counts.sort_unstable_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

    let max_length = sorted_word_counts
        .iter()
        .map(|(word, _)| word.len())
        .max()
        .unwrap_or(0);

    for (word, count) in sorted_word_counts {
        println!("{:<width$} => {}", word, count, width = max_length);
    }
}

fn main() -> io::Result<()> {
    let contents = read_file("src/input.txt")?;
    let word_counts = process_words(&contents);
    print_word_counts(word_counts);

    Ok(())
}
