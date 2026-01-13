use std::fmt;
use std::fmt::Formatter;
use crate::name_entity::NameConfig;
use crate::name_entity::NameEntity;
use crate::graded_set::{GradedSet, GradedSetError};
use crate::linguistic_prefs::{LinguisticPrefs, LinguisticPrefsError};
use rand::Rng;
use crate::helpers;

#[derive(Debug, Clone)]
pub struct NameGenEngine<R: Rng, C: NameConfig> {
    rng: R,
    prefs: LinguisticPrefs,
    config: C,
}

#[derive(Debug)]
pub enum NameGenError {
    GradedSet(GradedSetError),
    LinguisticPrefs(LinguisticPrefsError),
}

impl From<LinguisticPrefsError> for NameGenError {
    fn from(value: LinguisticPrefsError) -> Self {
        NameGenError::LinguisticPrefs(value)
    }
}

impl From<GradedSetError> for NameGenError {
    fn from(value: GradedSetError) -> Self {
        NameGenError::GradedSet(value)
    }
}

impl fmt::Display for NameGenError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            NameGenError::GradedSet(e) => write!(f, "graded set error: {}", e),
            NameGenError::LinguisticPrefs(e) => write!(f, "linguistic prefs error: {}", e),
        }
    }
}

impl std::error::Error for NameGenError {}

impl<R: Rng, C: NameConfig> NameGenEngine<R, C> {
    pub fn new(rng: R, prefs: LinguisticPrefs, config: C) -> Self {
        Self {
            rng,
            prefs,
            config,
        }
    }

    /// Generates a new `NameEntity` using the data passed on the `NameGenEngine`.
    ///
    /// Returns `NameEntity<C>` where C the `NameConfig` used in its constructor.
    ///
    /// ```no_run
    ///
    /// fn trigger_generate_new_name() -> NameEntity {
    ///     let rng = StdRng::seed_from_u64(42);
    ///
    ///     let prefs = generate_dummy_name_prefs();
    ///
    ///     let mut engine = NameGenEngine::new(rng, prefs, TestConfig);
    ///
    ///     let name = engine.generate_new_name();
    ///
    ///     name
    /// }
    ///
    /// ```
    ///
    pub fn generate_new_name(&mut self) -> NameEntity<C> {
        let first_name = self.run_generator();

        let second_name = if self.prefs.only_first_name {
            String::new()
        } else {
            self.run_generator()
        };

        NameEntity::new(first_name, second_name, self.config.clone())
    }

    fn run_generator(&mut self) -> String {
        let mut name = String::new();



        let min_syllables: i32 = self.prefs.min_syllables;
        let max_syllables: i32 = self.prefs.max_syllables;

        let current_syllables_number = self.rng.random_range(min_syllables..max_syllables);

        for _i in 0..current_syllables_number {
            let current_syllable_grade: f32 = self.prefs.syllable_grade;
            name += self.compose_syllable(current_syllable_grade).as_str();
        }

        name
    }

    fn compose_syllable(&mut self, current_syllable_grade: f32) -> String {
        let rng = &mut self.rng;
        let prefs = &self.prefs;

        let vowels = &prefs.vowels;
        let consonants = &prefs.consonants;
        let double_vowels = &prefs.double_vowels;
        let double_consonants = &prefs.double_consonants;

        let mut syllable = String::new();
        let mut syllable_grade: f32 = 0.0;
        let mut is_next_vowel: bool = Self::decide_next_selection(rng, prefs.probability_of_vowel);
        let mut is_next_double: bool = Self::decide_next_selection(rng, prefs.probability_of_double);

        while current_syllable_grade > syllable_grade {
            let active_grades_set = match (is_next_vowel, is_next_double) {
                (true, true) => double_vowels,
                (true, false) => vowels,
                (false, true) => double_consonants,
                (false, false) => consonants,
            };

            let (part, grade) = helpers::select_syllable_part(rng, active_grades_set);
            syllable.push_str(part);
            syllable_grade += grade;

            is_next_vowel = Self::decide_next_selection(rng, prefs.probability_of_vowel);
            is_next_double = Self::decide_next_selection(rng, prefs.probability_of_double);

        }
        syllable
    }

    fn decide_next_selection(rng: &mut R, threshold: f64) -> bool {
        rng.random_range(0.0..1.0) < threshold
    }
}


#[cfg(test)]
mod tests {
    use rand::rngs::StdRng;
    use rand::SeedableRng;
    use crate::helpers::select_syllable_part;
    use super::*;

    #[derive(Debug, Clone, PartialEq)]
    struct DummyConfig;

    impl NameConfig for DummyConfig {
        fn name_splitter(&self) -> &str { " " }
        fn title_splitter(&self) -> &str { " " }
        fn parent_name_splitter(&self) -> &str { " " }
    }

    fn generate_dummy_name_prefs() -> LinguisticPrefs {
        let vowels = GradedSet::new(vec!["a".into()], vec![0.6]).unwrap();
        let consonants = GradedSet::new(vec!["c".into()], vec![0.6]).unwrap();
        let double_vowels = GradedSet::new(vec!["aa".into()], vec![1.0]).unwrap();
        let double_consonants = GradedSet::new(vec!["bb".into()], vec![1.0]).unwrap();

        let prefs: LinguisticPrefs = LinguisticPrefs::new(
            vowels, consonants, double_vowels, double_consonants, 0.4, 0.6,
            3, 7, 2.2, false).unwrap();
        prefs
    }


    #[test]
    fn select_syllable_part_appends_symbol_and_grade() {
        let mut rng = StdRng::seed_from_u64(42);

        let set = GradedSet::new(vec!["ka".into()], vec![1.25]).unwrap();


        let (part, grade) = select_syllable_part(
            &mut rng,
            &set
        );

        assert_eq!(part, "ka");
        assert_eq!(grade, 1.25);
    }

    #[test]
    fn compose_syllable_reaches_required_grade() {
        let rng = StdRng::seed_from_u64(42);

        let prefs = generate_dummy_name_prefs();

        let mut engine = NameGenEngine::new(rng, prefs, DummyConfig);

        let syllable = engine.compose_syllable(3.0);

        // minimal invariant: grade threshold satisfied ⇒ non-empty
        assert!(!syllable.is_empty());
    }

    #[test]
    fn compose_syllable_always_terminates() {
        let rng = StdRng::seed_from_u64(42);

        let prefs = generate_dummy_name_prefs();

        let mut engine = NameGenEngine::new(rng, prefs, DummyConfig);

        let syllable = engine.compose_syllable(3.0);

        assert_eq!(syllable, "bbccbb");
    }

    #[test]
    fn run_generator_returns_non_empty_string() {
        let rng = StdRng::seed_from_u64(42);

        let prefs = generate_dummy_name_prefs();

        let mut engine = NameGenEngine::new(rng, prefs, DummyConfig);

        let name = engine.run_generator();

        assert!(!name.is_empty());
    }

    #[test]
    fn error_propagation_linguistic_prefs() {
        fn build_prefs() -> Result<LinguisticPrefs, NameGenError> {
            let vowels = GradedSet::new(vec!["a".into()], vec![1.0])?;
            let consonants = GradedSet::new(vec!["b".into()], vec![0.8])?;
            let double_vowels = GradedSet::new(vec!["aa".into()], vec![0.5])?;
            let double_consonants = GradedSet::new(vec!["bb".into()], vec![0.4])?;

            // This will fail — min equals max
            let prefs = LinguisticPrefs::new(
                vowels, consonants, double_vowels, double_consonants,
                0.4, 0.6,
                5, 5,  // Invalid: min == max
                0.9, true
            )?;

            Ok(prefs)
        }

        let result = build_prefs();
        assert!(matches!(result, Err(NameGenError::LinguisticPrefs(_))));
    }

    #[test]
    fn error_propagation_graded_set() {
        fn build_prefs() -> Result<LinguisticPrefs, NameGenError> {
            // This will fail — empty vectors
            let vowels = GradedSet::new(vec![], vec![])?;
            let consonants = GradedSet::new(vec!["b".into()], vec![0.8])?;
            let double_vowels = GradedSet::new(vec!["aa".into()], vec![0.5])?;
            let double_consonants = GradedSet::new(vec!["bb".into()], vec![0.4])?;

            // This will fail — min equals max
            let prefs = LinguisticPrefs::new(
                vowels, consonants, double_vowels, double_consonants,
                0.4, 0.6,
                5, 6,
                0.9, true
            )?;

            Ok(prefs)
        }

        let result = build_prefs();
        assert!(matches!(result, Err(NameGenError::GradedSet(_))));
    }
}