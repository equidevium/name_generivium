use std::fmt;
use std::fmt::Formatter;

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

impl fmt::Display for GradedSetError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            GradedSetError::LengthMismatch { symbols, grades } => {
                write!(
                    f,
                    "length mismatch: {} symbols but {} grades",
                    symbols, grades
                )
            }
            GradedSetError::EmptySet => write!(f, "graded set must not be empty"),
        }
    }
}

impl std::error::Error for GradedSetError {}

impl GradedSet {


    /// Creates a new `GradedSet` from symbols and their grades
    ///
    /// # Arguments
    ///
    /// * `symbols`: The list f symbols (e.g., vowels, consonants)
    /// * `grades`: The weight/grade for each symbol
    ///
    /// returns: Result<GradedSet, GradedSetError>
    ///
    /// # Errors
    ///
    /// Returns `GradedSetError::LengthMismatch` if vectors have different lengths.
    /// Returns `GradedSetError::EmptySet` if vectors are empty.
    /// 
    /// # Examples
    ///
    /// ```
    /// let set = GradedSet::new(
    ///     vec!["a".into(), "e".into()],
    ///     vec![1.0, 0.8],
    /// ).unwrap();
    /// ```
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

#[cfg(test)]
mod tests {
    use crate::graded_set::{GradedSet, GradedSetError};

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
    fn graded_set_new_fails_on_empty_set() {
        let result = GradedSet::new(vec![], vec![]);


        assert!(matches!(result, Err(GradedSetError::EmptySet)));
    }

    #[test]
    fn empty_set_error_has_readable_message(){
        let result = GradedSet::new(vec![], vec![]).unwrap_err();

        assert_eq!(result.to_string(), "graded set must not be empty");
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
}