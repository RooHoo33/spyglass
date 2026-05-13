#[derive(Debug, PartialEq)]
struct WordLocation {
    line: u32,
    column: u32,
}

#[derive(Debug, PartialEq)]
struct WordEntry {
    word: String,
    file_path: String,
    location: WordLocation,
}

impl Display for WordEntry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}, {}, ({},{})",
            self.word, self.file_path, self.location.line, self.location.column
        )
    }
}

use std::{fmt::Display, fs};
fn main() {
    let file_path = "src/example.md";
    let contents = fs::read_to_string(file_path).expect("Should have been able to read the file");
    let entries = build_word_entries(file_path, contents);
    entries.iter().for_each(|entry| print!("{entry}\n"));
}

fn build_word_entries(file_path: &str, file_content: String) -> Vec<WordEntry> {
    let mut enrtries = Vec::new();
    let mut current_word = String::new();
    let mut line = 0;
    let mut colum = 0;
    let mut index_of_col_zero: u32 = 0;

    file_content.char_indices().for_each(|(index, char)| {
        if char.is_alphanumeric() {
            if current_word.len() == 0 {
                colum = index as u32 - index_of_col_zero
            }
            current_word.push(char);
        } else if current_word.len() > 0 {
            enrtries.push(WordEntry {
                word: current_word.clone(),
                file_path: file_path.to_string(),
                location: WordLocation {
                    line: line,
                    column: colum,
                },
            });
            current_word.clear();
        }
        if char == '\n' {
            line += 1;
            colum = 0;
            index_of_col_zero = (index + 1) as u32;
        }
    });
    enrtries
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn can_extract_words_as_expected() {
        let input = "Hi !How are?you
123 weather
        ";

        let result = build_word_entries("example.txt", input.to_string());

        assert_eq!(
            result[0],
            WordEntry {
                word: "Hi".to_string(),
                file_path: "example.txt".to_string(),
                location: WordLocation { line: 0, column: 0 }
            }
        );
        assert_eq!(
            result[1],
            WordEntry {
                word: "How".to_string(),
                file_path: "example.txt".to_string(),
                location: WordLocation { line: 0, column: 4 }
            }
        );
        assert_eq!(
            result[2],
            WordEntry {
                word: "are".to_string(),
                file_path: "example.txt".to_string(),
                location: WordLocation { line: 0, column: 8 }
            }
        );
        assert_eq!(
            result[3],
            WordEntry {
                word: "you".to_string(),
                file_path: "example.txt".to_string(),
                location: WordLocation {
                    line: 0,
                    column: 12
                }
            }
        );
        assert_eq!(
            result[4],
            WordEntry {
                word: "123".to_string(),
                file_path: "example.txt".to_string(),
                location: WordLocation { line: 1, column: 0 }
            }
        );
        assert_eq!(
            result[5],
            WordEntry {
                word: "weather".to_string(),
                file_path: "example.txt".to_string(),
                location: WordLocation { line: 1, column: 4 }
            }
        )
    }
}
