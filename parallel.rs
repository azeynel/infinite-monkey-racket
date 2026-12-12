use rand::RngExt;
use rayon::prelude::*;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::time::Instant;

struct SequenceSummary {
    match_counts: HashMap<String, u64>,
    total_words: u64,
    word_count: u64,
    runs: Vec<Vec<String>>,
    prefix_run: Vec<String>,
    suffix_run: Vec<String>,
    all_match: bool,
}

impl SequenceSummary {
    fn new() -> Self {
        Self {
            match_counts: HashMap::new(),
            total_words: 0,
            word_count: 0,
            runs: Vec::new(),
            prefix_run: Vec::new(),
            suffix_run: Vec::new(),
            all_match: true,
        }
    }
}

struct SequenceBuilder {
    summary: SequenceSummary,
    current_run: Vec<String>,
    prefix_open: bool,
}

impl SequenceBuilder {
    fn new() -> Self {
        Self {
            summary: SequenceSummary::new(),
            current_run: Vec::new(),
            prefix_open: true,
        }
    }

    fn process_word(&mut self, word: &str, dictionary: &HashSet<String>) {
        if word.is_empty() {
            return;
        }

        self.summary.total_words += 1;
        self.summary.word_count += 1;

        if dictionary.contains(word) {
            let owned_word = word.to_string();

            *self
                .summary
                .match_counts
                .entry(owned_word.clone())
                .or_insert(0) += 1;

            self.current_run.push(owned_word.clone());

            if self.prefix_open {
                self.summary.prefix_run.push(owned_word);
            }
        } else {
            self.summary.all_match = false;
            self.prefix_open = false;

            if self.current_run.len() >= 2 {
                self.summary
                    .runs
                    .push(std::mem::take(&mut self.current_run));
            } else {
                self.current_run.clear();
            }
        }
    }

    fn finish(mut self) -> SequenceSummary {
        self.summary.suffix_run = self.current_run.clone();

        if self.current_run.len() >= 2 {
            self.summary.runs.push(self.current_run);
        }

        self.summary
    }
}

struct ChunkResult {
    has_space: bool,
    leading: String,
    trailing: String,
    fragment: String,
    char_count: u64,
    interior: SequenceSummary,
}

fn combine(mut a: SequenceSummary, mut b: SequenceSummary) -> SequenceSummary {
    if a.word_count == 0 {
        return b;
    }

    if b.word_count == 0 {
        return a;
    }

    let joins = !a.suffix_run.is_empty() && !b.prefix_run.is_empty();

    let mut prefix_run = a.prefix_run.clone();

    if a.all_match {
        prefix_run.extend(b.prefix_run.iter().cloned());
    }

    let mut suffix_run = b.suffix_run.clone();

    if b.all_match {
        let mut combined = a.suffix_run.clone();
        combined.extend(b.suffix_run.iter().cloned());
        suffix_run = combined;
    }

    let all_match = a.all_match && b.all_match;
    let total_words = a.total_words + b.total_words;
    let word_count = a.word_count + b.word_count;

    let mut runs = std::mem::take(&mut a.runs);
    let mut b_runs = std::mem::take(&mut b.runs);

    if joins {
        if a.suffix_run.len() >= 2 {
            runs.pop();
        }

        if b.prefix_run.len() >= 2 {
            b_runs.remove(0);
        }

        let mut merged_run = a.suffix_run;
        merged_run.extend(b.prefix_run);

        runs.push(merged_run);
    }

    runs.extend(b_runs);

    for (word, count) in b.match_counts {
        *a.match_counts.entry(word).or_insert(0) += count;
    }

    SequenceSummary {
        match_counts: a.match_counts,
        total_words,
        word_count,
        runs,
        prefix_run,
        suffix_run,
        all_match,
    }
}

fn word_summary(word: &str, dictionary: &HashSet<String>) -> SequenceSummary {
    let mut builder = SequenceBuilder::new();
    builder.process_word(word, dictionary);
    builder.finish()
}

struct ChunkProcessor {
    current_word: String,
    leading: String,
    has_space: bool,
    char_count: u64,
    builder: SequenceBuilder,
}

impl ChunkProcessor {
    fn new() -> Self {
        Self {
            current_word: String::new(),
            leading: String::new(),
            has_space: false,
            char_count: 0,
            builder: SequenceBuilder::new(),
        }
    }

    fn push_char(&mut self, ch: char, dictionary: &HashSet<String>) {
        self.char_count += 1;
        if ch == ' ' {
            if !self.has_space {
                self.has_space = true;
                self.leading = std::mem::take(&mut self.current_word);
            } else {
                self.builder.process_word(&self.current_word, dictionary);
                self.current_word.clear();
            }
        } else {
            self.current_word.push(ch);
        }
    }

    fn finish(self) -> ChunkResult {
        if !self.has_space {
            return ChunkResult {
                has_space: false,
                leading: String::new(),
                trailing: String::new(),
                fragment: self.current_word,
                char_count: self.char_count,
                interior: SequenceSummary::new(),
            };
        }

        ChunkResult {
            has_space: true,
            leading: self.leading,
            trailing: self.current_word,
            fragment: String::new(),
            char_count: self.char_count,
            interior: self.builder.finish(),
        }
    }
}
fn decode_value(value: u16) -> [usize; 3] {
    let mut number = value as usize;
    let mut result = [0; 3];

    for i in 0..3 {
        result[i] = number % 27;
        number /= 27;
    }

    result
}
fn decode_characters(value: u16) -> [char; 3] {
    let alphabet = b"abcdefghijklmnopqrstuvwxyz ";
    let indices = decode_value(value);

    [
        alphabet[indices[0]] as char,
        alphabet[indices[1]] as char,
        alphabet[indices[2]] as char,
    ]
}
fn generate_chunk(char_count: u64, dictionary: &HashSet<String>) -> ChunkResult {
    let mut rng = rand::rng();

    let mut processor = ChunkProcessor::new();

    let mut buffer = [0u8; 65536];
    let mut generated = 0u64;

    while generated < char_count {
        rng.fill(&mut buffer);

        for pair in buffer.chunks_exact(2) {
            let value = u16::from_le_bytes([pair[0], pair[1]]);

            if value < 59049 {
                let characters = decode_characters(value);

                for ch in characters {
                    if generated == char_count {
                        break;
                    }

                    generated += 1;
                    processor.push_char(ch, dictionary);
                }
            }

            if generated == char_count {
                break;
            }
        }
    }

    processor.finish()
}

fn combine_chunks(results: Vec<ChunkResult>, dictionary: &HashSet<String>) -> SequenceSummary {
    let mut total = SequenceSummary::new();
    let mut pending = String::new();

    for chunk in results {
        if !chunk.has_space {
            pending.push_str(&chunk.fragment);
            continue;
        }

        let mut boundary_word = std::mem::take(&mut pending);
        boundary_word.push_str(&chunk.leading);

        if !boundary_word.is_empty() {
            let boundary_summary = word_summary(&boundary_word, dictionary);
            total = combine(total, boundary_summary);
        }

        total = combine(total, chunk.interior);

        pending = chunk.trailing;
    }

    if !pending.is_empty() {
        let final_summary = word_summary(&pending, dictionary);
        total = combine(total, final_summary);
    }

    total
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let k: u64 = 100_000_000_000;
    let chunk_size: u64 = 10_000_000;
    let num_chunks = k.div_ceil(chunk_size);

    let dictionary_text = fs::read_to_string("hamlet-words.txt")?;

    let dictionary: HashSet<String> = dictionary_text
        .lines()
        .map(|word| word.trim().to_string())
        .filter(|word| !word.is_empty())
        .collect();

    rayon::ThreadPoolBuilder::new()
        .num_threads(8)
        .build_global()
        .unwrap();

    println!("Rayon thread count: {}", rayon::current_num_threads());
    println!("Number of chunks: {}", num_chunks);

    let start = Instant::now();

    let results: Vec<ChunkResult> = (0..num_chunks)
        .into_par_iter()
        .map(|chunk_index| {
            let remaining = k - chunk_index * chunk_size;
            let chars_in_chunk = remaining.min(chunk_size);

            generate_chunk(chars_in_chunk, &dictionary)
        })
        .collect();
    let total_generated: u64 = results.iter().map(|chunk| chunk.char_count).sum();

    assert_eq!(
        total_generated, k,
        "Generated character count does not match requested k!"
    );

    let total = combine_chunks(results, &dictionary);

    let total_matches: u64 = total.match_counts.values().sum();

    println!();
    println!("Generated characters (k): {}", total_generated);
    println!("Total number of words: {}", total.total_words);
    println!("Hamlet dictionary size: {}", dictionary.len());
    println!("Unique matched words: {}", total.match_counts.len());
    println!("Total matches (including repetitions): {}", total_matches);

    let mut by_length: HashMap<usize, (usize, u64)> = HashMap::new();

    for (word, count) in &total.match_counts {
        let entry = by_length.entry(word.len()).or_insert((0, 0));
        entry.0 += 1;
        entry.1 += count;
    }

    println!("\nMatches by word length:");

    let mut lengths: Vec<usize> = by_length.keys().copied().collect();
    lengths.sort_unstable();

    for len in lengths {
        let (unique, count) = by_length[&len];

        println!(
            "{} letters: {} unique words, {} total matches",
            len, unique, count
        );
    }

    let mut run_counts: HashMap<usize, u64> = HashMap::new();

    for run in &total.runs {
        *run_counts.entry(run.len()).or_insert(0) += 1;
    }

    println!("\nRun counts by length:");

    let mut run_lengths: Vec<usize> = run_counts.keys().copied().collect();
    run_lengths.sort_unstable();

    for len in run_lengths {
        println!("{}-word runs: {}", len, run_counts[&len]);
    }

    println!("\nRuns of four or more words:");

    let long_runs: Vec<&Vec<String>> = total.runs.iter().filter(|run| run.len() >= 4).collect();

    if long_runs.is_empty() {
        println!("No runs of four or more words found.");
    } else {
        for run in &long_runs {
            println!("{} words: {}", run.len(), run.join(" "));
        }
    }

    println!("Total runs of four or more words: {}", long_runs.len());

    println!("\nLongest run:");

    if let Some(longest_run) = total.runs.iter().max_by_key(|run| run.len()) {
        println!("Length: {} words", longest_run.len());
        println!("{}", longest_run.join(" "));
    } else {
        println!("No run of two or more consecutive words found.");
    }

    println!("\nElapsed time: {:.3?}", start.elapsed());

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn word_split_across_chunks() {
        let dictionary: HashSet<String> = ["hamlet"].iter().map(|word| word.to_string()).collect();

        let first_chunk = ChunkResult {
            has_space: true,
            leading: "to".to_string(),
            trailing: "ham".to_string(),
            fragment: String::new(),
            char_count: 0,
            interior: SequenceSummary::new(),
        };

        let second_chunk = ChunkResult {
            has_space: true,
            leading: "let".to_string(),
            trailing: String::new(),
            fragment: String::new(),
            char_count: 0,
            interior: SequenceSummary::new(),
        };

        let total = combine_chunks(vec![first_chunk, second_chunk], &dictionary);

        assert_eq!(total.total_words, 2);
        assert_eq!(total.match_counts.get("hamlet"), Some(&1));
        assert!(!total.match_counts.contains_key("ham"));
        assert!(!total.match_counts.contains_key("let"));
    }

    #[test]
    fn word_split_across_multiple_chunks() {
        let dictionary: HashSet<String> = ["hamlet", "a"]
            .iter()
            .map(|word| word.to_string())
            .collect();

        let first_chunk = ChunkResult {
            has_space: false,
            leading: String::new(),
            trailing: String::new(),
            fragment: "ham".to_string(),
            char_count: 0,
            interior: SequenceSummary::new(),
        };

        let second_chunk = ChunkResult {
            has_space: false,
            leading: String::new(),
            trailing: String::new(),
            fragment: "le".to_string(),
            char_count: 0,
            interior: SequenceSummary::new(),
        };

        let third_chunk = ChunkResult {
            has_space: true,
            leading: "t".to_string(),
            trailing: "a".to_string(),
            fragment: String::new(),
            char_count: 0,
            interior: SequenceSummary::new(),
        };

        let total = combine_chunks(vec![first_chunk, second_chunk, third_chunk], &dictionary);

        assert_eq!(total.total_words, 2);
        assert_eq!(total.match_counts.get("hamlet"), Some(&1));
        assert_eq!(total.match_counts.get("a"), Some(&1));
    }
    #[test]
    fn matching_run_across_chunk_boundary() {
        let dictionary: HashSet<String> = ["a", "he", "to", "be"]
            .iter()
            .map(|word| word.to_string())
            .collect();

        let first_chunk = ChunkResult {
            has_space: true,
            leading: "a".to_string(),
            trailing: "he".to_string(),
            fragment: String::new(),
            char_count: 0,
            interior: SequenceSummary::new(),
        };

        let second_chunk = ChunkResult {
            has_space: true,
            leading: String::new(),
            trailing: "be".to_string(),
            fragment: String::new(),
            char_count: 0,
            interior: word_summary("to", &dictionary),
        };

        let total = combine_chunks(vec![first_chunk, second_chunk], &dictionary);

        assert_eq!(total.total_words, 4);
        assert_eq!(total.runs.len(), 1);
        assert_eq!(
            total.runs[0],
            vec![
                "a".to_string(),
                "he".to_string(),
                "to".to_string(),
                "be".to_string(),
            ]
        );
    }
    #[test]
    fn non_matching_word_breaks_run() {
        let dictionary: HashSet<String> = ["a", "he", "to", "be"]
            .iter()
            .map(|word| word.to_string())
            .collect();

        let first_chunk = ChunkResult {
            has_space: true,
            leading: "a".to_string(),
            trailing: "xyz".to_string(),
            fragment: String::new(),
            char_count: 0,
            interior: word_summary("he", &dictionary),
        };

        let second_chunk = ChunkResult {
            has_space: true,
            leading: String::new(),
            trailing: "be".to_string(),
            fragment: String::new(),
            char_count: 0,
            interior: word_summary("to", &dictionary),
        };

        let total = combine_chunks(vec![first_chunk, second_chunk], &dictionary);

        assert_eq!(total.total_words, 5);
        assert_eq!(total.runs.len(), 2);
        assert_eq!(total.runs[0], vec!["a".to_string(), "he".to_string()]);
        assert_eq!(total.runs[1], vec!["to".to_string(), "be".to_string()]);
    }

    #[test]
    fn chunk_processor_splits_words_correctly() {
        let dictionary: HashSet<String> = ["hamlet", "to", "be"]
            .iter()
            .map(|word| word.to_string())
            .collect();

        let mut processor = ChunkProcessor::new();

        for ch in "hamlet to be".chars() {
            processor.push_char(ch, &dictionary);
        }

        let result = processor.finish();

        assert!(result.has_space);
        assert_eq!(result.leading, "hamlet");
        assert_eq!(result.trailing, "be");

        assert_eq!(result.interior.total_words, 1);
        assert_eq!(result.interior.match_counts.get("to"), Some(&1));
    }

    #[test]
    fn chunk_without_spaces() {
        let dictionary: HashSet<String> = ["hamlet"].iter().map(|word| word.to_string()).collect();

        let mut processor = ChunkProcessor::new();

        for ch in "hamlet".chars() {
            processor.push_char(ch, &dictionary);
        }

        let result = processor.finish();

        assert!(!result.has_space);
        assert_eq!(result.fragment, "hamlet");
        assert!(result.leading.is_empty());
        assert!(result.trailing.is_empty());
        assert_eq!(result.interior.total_words, 0);
    }

    #[test]
    fn consecutive_spaces_do_not_create_empty_words() {
        let dictionary: HashSet<String> = ["a", "he", "to"]
            .iter()
            .map(|word| word.to_string())
            .collect();

        let mut processor = ChunkProcessor::new();

        for ch in "a  he   to".chars() {
            processor.push_char(ch, &dictionary);
        }

        let result = processor.finish();

        assert!(result.has_space);
        assert_eq!(result.leading, "a");
        assert_eq!(result.trailing, "to");
        assert_eq!(result.interior.total_words, 1);
        assert_eq!(result.interior.match_counts.get("he"), Some(&1));
    }
    #[test]
    fn decode_value_is_uniform() {
        let mut counts = [[0u32; 27]; 3];

        for value in 0..59049 {
            let indices = decode_value(value);

            for position in 0..3 {
                assert!(indices[position] < 27);
                counts[position][indices[position]] += 1;
            }
        }

        for position in 0..3 {
            for symbol in 0..27 {
                assert_eq!(counts[position][symbol], 2187);
            }
        }
    }
    #[test]
    fn rejection_threshold_is_correct() {
        assert_eq!(59049, 3 * 27 * 27 * 27);
        assert!(decode_value(59048).iter().all(|&index| index < 27));
    }
    #[test]
    fn decode_characters_returns_correct_symbols() {
        assert_eq!(decode_characters(0), ['a', 'a', 'a']);
        assert_eq!(decode_characters(1), ['b', 'a', 'a']);
        assert_eq!(decode_characters(27), ['a', 'b', 'a']);
        assert_eq!(decode_characters(729), ['a', 'a', 'b']);
    }
    #[test]
    fn generate_chunk_returns_valid_result() {
        let dictionary: HashSet<String> = ["a", "i", "to", "be"]
            .iter()
            .map(|word| word.to_string())
            .collect();

        let result = generate_chunk(100, &dictionary);
        assert_eq!(result.char_count, 100);

        if result.has_space {
            assert!(result.fragment.is_empty());
        } else {
            assert!(result.leading.is_empty());
            assert!(result.trailing.is_empty());
            assert_eq!(result.interior.total_words, 0);
        }
    }
    #[test]
    fn chunk_processor_counts_characters() {
        let dictionary: HashSet<String> = HashSet::new();
        let mut processor = ChunkProcessor::new();

        for ch in "hamlet to be".chars() {
            processor.push_char(ch, &dictionary);
        }

        let result = processor.finish();

        assert_eq!(result.char_count, 12);
    }
}
