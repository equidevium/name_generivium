#[derive(Debug, Clone)]
pub struct GradedSet {
    symbols: Vec<String>,
    grades: Vec<f32>,
}

#[derive(Debug)]
pub enum GradedSetError {
    LengthMismatch { symbols: usize, grades: usize },
    EmptySet,
}

impl GradedSet {
    pub fn new(symbols: Vec<String>, grades: Vec<f32>) -> Result<Self, GradedSetError> {
        if symbols.len() != grades.len() {
            return Err(GradedSetError::LengthMismatch {
                symbols: symbols.len(),
                grades: grades.len(),
            });
        }

        if symbols.is_empty() {
            return Err(GradedSetError::EmptySet);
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

pub struct LinguisticPrefs {
    pub only_first_name: bool,
    pub vowels: GradedSet,
    pub consonants: GradedSet,
    pub double_vowels: GradedSet,
    pub double_consonants: GradedSet,
    pub probability_of_vowel: f64,
    pub probability_of_double: f64,
    pub min_syllables: i32,
    pub max_syllables: i32,
    pub syllable_grade: f32,
}

impl LinguisticPrefs {
    pub fn new(
        vowels: GradedSet,
        consonants: GradedSet,
        double_vowels: GradedSet,
        double_consonants: GradedSet,
        probability_of_vowel: f64,
        probability_of_double: f64,
        min_syllables: i32,
        max_syllables: i32,
        syllable_grade: f32,
        only_first_name: bool,
    ) -> Self {
        Self {
            vowels,
            consonants,
            double_vowels,
            double_consonants,
            probability_of_vowel,
            probability_of_double,
            min_syllables,
            max_syllables,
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

    #[test]
    fn graded_set_new_fails_on_length_mismatch() {
        let result = GradedSet::new(
            vec!["a".to_string(), "e".to_string()],
            vec![1.0],
        );

        match result {
            Err(GradedSetError::LengthMismatch { symbols, grades }) => {
                assert_eq!(symbols, 2);
                assert_eq!(grades, 1);
            }
            _ => panic!("expected LengthMismatch error"),
        }
    }

    #[test]
    fn graded_set_allows_empty_collections() {
        let result = GradedSet::new(vec![], vec![]);

        assert!(result.is_err());
    }

    #[test]
    fn graded_set_len_and_is_empty_are_consistent() {
        let set = GradedSet::new(
            vec!["a".to_string()],
            vec![0.9],
        ).unwrap();

        assert_eq!(set.len(), 1);
        assert!(!set.is_empty());
    }

    #[test]
    fn graded_set_symbol_access_is_safe() {
        let set = GradedSet::new(
            vec!["a".to_string(), "e".to_string()],
            vec![1.0, 0.8],
        ).unwrap();

        assert_eq!(set.symbol(0), Some("a"));
        assert_eq!(set.symbol(1), Some("e"));
        assert_eq!(set.symbol(2), None);
    }

    #[test]
    fn graded_set_grade_access_is_safe() {
        let set = GradedSet::new(
            vec!["a".to_string()],
            vec![0.75],
        ).unwrap();

        assert_eq!(set.grade(0), Some(0.75));
        assert_eq!(set.grade(1), None);
    }

    #[test]
    fn name_prefs_new_wires_fields_correctly() {
        let vowels = GradedSet::new(vec!["a".into()], vec![1.0]).unwrap();
        let consonants = GradedSet::new(vec!["b".into()], vec![0.8]).unwrap();
        let double_vowels = GradedSet::new(vec!["aa".into()], vec![0.5]).unwrap();
        let double_consonants = GradedSet::new(vec!["bb".into()], vec![0.4]).unwrap();

        let prefs = LinguisticPrefs::new(
            vowels,
            consonants,
            double_vowels,
            double_consonants,
            0.4,
            0.6,
            3,
            7,
            0.9,
            true,
        );

        assert_eq!(prefs.vowels.len(), 1);
        assert_eq!(prefs.consonants.len(), 1);
        assert_eq!(prefs.min_syllables, 3);
        assert_eq!(prefs.max_syllables, 7);
        assert_eq!(prefs.syllable_grade, 0.9);
        assert!(prefs.only_first_name);
    }
}
