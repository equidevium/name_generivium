#[derive(Debug, Clone)]
pub struct GradedSet {
    symbols: Vec<String>,
    grades: Vec<f32>,
}

#[derive(Debug)]
pub enum GradedSetError {
    LengthMismatch { symbols: usize, grades: usize },
}

impl GradedSet {
    pub fn new(symbols: Vec<String>, grades: Vec<f32>) -> Result<Self, GradedSetError> {
        if symbols.len() != grades.len() {
            return Err(GradedSetError::LengthMismatch {
                symbols: symbols.len(),
                grades: grades.len(),
            });
        }

        Ok(Self { symbols, grades })
    }

    pub fn len(&self) -> usize {
        self.symbols.len()
    }

    pub fn is_empty(&self) -> bool {
        self.symbols.is_empty()
    }

    pub fn symbol(&self, index: usize) -> Option<&str> {
        self.symbols.get(index).map(|s| s.as_str())
    }

    pub fn grade(&self, index: usize) -> Option<f32> {
        self.grades.get(index).copied()
    }
}

pub struct NamePrefs {
    pub only_first_name: bool,
    pub vowels: GradedSet,
    pub consonants: GradedSet,
    pub double_vowels: GradedSet,
    pub double_consonants: GradedSet,
    pub number_of_syllables: i32,
    pub syllable_grade: f32,
}

impl NamePrefs {
    pub fn new(
        vowels: GradedSet,
        consonants: GradedSet,
        double_vowels: GradedSet,
        double_consonants: GradedSet,
        number_of_syllables: i32,
        syllable_grade: f32,
        only_first_name: bool,
    ) -> Self {
        Self {
            vowels,
            consonants,
            double_vowels,
            double_consonants,
            number_of_syllables,
            syllable_grade,
            only_first_name,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vallidating_collections_size_on_new_graded_set() {
        let testing_set =
            GradedSet::new(vec!["a".to_string(), "e".to_string()], vec![1.0, 0.8]).unwrap();
        assert_eq!(testing_set.len(), 2);
        println!("{:?}", testing_set.grades);
        println!("{:?}", testing_set.symbols);
    }
}
