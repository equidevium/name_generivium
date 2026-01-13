use std::fmt::Formatter;
use crate::graded_set::GradedSet;

#[derive(Debug, Clone)]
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
    ) -> Result<Self, LinguisticPrefsError> {

        if min_syllables >= max_syllables {
            return Err(LinguisticPrefsError::InvalidSyllableRange {
                min: min_syllables,
                max: max_syllables,
            });
        }

        if probability_of_double < 0.0 || probability_of_double > 1.0 {
            return Err(LinguisticPrefsError::InvalidProbability {
                name: "double",
                value: probability_of_double,
            })
        }

        if probability_of_vowel < 0.0 || probability_of_vowel > 1.0 {
            return Err(LinguisticPrefsError::InvalidProbability {
                name: "vowel",
                value: probability_of_vowel,
            })
        }

        Ok(Self {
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
        })
    }
}

#[derive(Debug)]
pub enum LinguisticPrefsError {
    InvalidSyllableRange { min: i32, max: i32 },
    InvalidProbability { name: &'static str, value: f64 },
}

impl std::fmt::Display for LinguisticPrefsError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            LinguisticPrefsError::InvalidSyllableRange { min, max } => {
                write!(f, "invalid syllable range: min ({}) must be less than max ({})", min, max)
            }
            LinguisticPrefsError::InvalidProbability { name, value } => {
                write!(f, "probability of {} is invalid: {}", name, value)
            }
        }
    }
}

impl std::error::Error for LinguisticPrefsError {}



#[cfg(test)]
mod tests {

    use super::*;



    #[test]
    fn linguistic_prefs_new_wires_fields_correctly() {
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
        ).unwrap();

        assert_eq!(prefs.vowels.len(), 1);
        assert_eq!(prefs.consonants.len(), 1);
        assert_eq!(prefs.min_syllables, 3);
        assert_eq!(prefs.max_syllables, 7);
        assert_eq!(prefs.syllable_grade, 0.9);
        assert!(prefs.only_first_name);
    }


    #[test]
    fn linguistic_prefs_new_fails_on_invalid_syllable_range() {
        let vowels = GradedSet::new(vec!["a".into()], vec![1.0]).unwrap();
        let consonants = GradedSet::new(vec!["b".into()], vec![0.8]).unwrap();
        let double_vowels = GradedSet::new(vec!["aa".into()], vec![0.5]).unwrap();
        let double_consonants = GradedSet::new(vec!["bb".into()], vec![0.4]).unwrap();

        let min = 4;
        let max = 4;

        let prefs = LinguisticPrefs::new(
            vowels,
            consonants,
            double_vowels,
            double_consonants,
            0.4,
            0.6,
            min,
            max,
            0.9,
            true,
        );

        assert!(prefs.is_err());

        let error = prefs.unwrap_err();

        assert!(matches!(error, LinguisticPrefsError::InvalidSyllableRange { .. }));
        assert_eq!(error.to_string(), "invalid syllable range: min (4) must be less than max (4)");
    }

    #[test]
    fn linguistic_prefs_new_fails_on_invalid_probability() {
        let vowels = GradedSet::new(vec!["a".into()], vec![1.0]).unwrap();
        let consonants = GradedSet::new(vec!["b".into()], vec![0.8]).unwrap();
        let double_vowels = GradedSet::new(vec!["aa".into()], vec![0.5]).unwrap();
        let double_consonants = GradedSet::new(vec!["bb".into()], vec![0.4]).unwrap();

        let probability_of_vowel = 4.0;
        let probability_of_double = 4.0;

        let prefs_invalid_vowel = LinguisticPrefs::new(
            vowels.clone(),
            consonants.clone(),
            double_vowels.clone(),
            double_consonants.clone(),
            probability_of_vowel,
            0.6,
            3,
            7,
            0.9,
            true,
        );

        assert!(prefs_invalid_vowel.is_err());

        let error_vowel = prefs_invalid_vowel.unwrap_err();

        assert!(matches!(error_vowel, LinguisticPrefsError::InvalidProbability { .. }));
        assert_eq!(error_vowel.to_string(), "probability of vowel is invalid: 4");

        let prefs_invalid_double = LinguisticPrefs::new(
            vowels,
            consonants,
            double_vowels,
            double_consonants,
            0.4,
            probability_of_double,
            3,
            7,
            0.9,
            true,
        );

        assert!(prefs_invalid_double.is_err());

        let error_double = prefs_invalid_double.unwrap_err();

        assert!(matches!(error_double, LinguisticPrefsError::InvalidProbability { .. }));
        assert_eq!(error_double.to_string(), "probability of double is invalid: 4");
    }

}
