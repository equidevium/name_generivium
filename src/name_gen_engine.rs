use crate::name_entity::NameConfig;
use crate::name_entity::NameEntity;
use crate::name_prefs::GradedSet;
use crate::name_prefs::NamePrefs;
use rand::Rng;

pub struct NameGenEngine<R: Rng, C: NameConfig> {
    rng: R,
    name_prefs: NamePrefs,
    config: C,
}

fn select_syllable_part<RN: Rng>(
    rng: &mut RN,
    selected_set: &GradedSet,
    out_part: &mut String,
    out_part_grade: &mut f32,

) {
    let length = selected_set.len();
    let idx = rng.random_range(0..length);

    let part = selected_set.symbol(idx).unwrap();
    let part_grade = selected_set.grade(idx).unwrap();
    out_part.push_str(part);
    *out_part_grade += part_grade;
}

impl<R: Rng, C: NameConfig> NameGenEngine<R, C> {
    pub fn new(rng: R, prefs: NamePrefs, config: C) -> Self {
        Self {
            rng,
            name_prefs: prefs,
            config,
        }
    }

    pub fn generate_new_name(&mut self) -> NameEntity<C> {
        let times_generator_will_run = match self.name_prefs.only_first_name {
            true => 1,
            false => 2,
        };

        let first_name = self.run_generator();

        let second_name = match times_generator_will_run == 2 {
            true => self.run_generator(),
            false => String::new(),
        };

        NameEntity::new(first_name, second_name, self.config.clone())
    }

    fn run_generator(&mut self) -> String {
        let mut name = String::new();



        let min_syllables: i32 = match self.name_prefs.number_of_syllables > 4 {
            true => self.name_prefs.number_of_syllables - 2,
            false => self.name_prefs.number_of_syllables,
        };
        let max_syllables: i32 = min_syllables + 4;

        let current_syllables_number = self.rng.random_range(min_syllables..max_syllables);

        for i in 0..current_syllables_number {
            let current_syllable_grade: f32 = self.name_prefs.syllable_grade;
            println!("starting building syllable {i}");
            name += self.compose_syllable(current_syllable_grade).as_str();
        }

        name
    }

    fn compose_syllable(&mut self, current_syllable_grade: f32) -> String {
        let rng = &mut self.rng;
        let prefs = &self.name_prefs;

        let vowels = &prefs.vowels;
        let consonants = &prefs.consonants;
        let double_vowels = &prefs.double_vowels;
        let double_consonants = &prefs.double_consonants;

        let mut active_grades_set: &GradedSet;

        let mut syllable = String::new();
        let mut syllable_grade: f32 = 0.0;
        let probability_of_vowel = 0.4;
        let probability_of_double = 0.6;
        let mut is_next_vowel: bool = Self::decide_next_selection(rng, probability_of_vowel);
        let mut is_next_double: bool = Self::decide_next_selection(rng, probability_of_double);

        while current_syllable_grade > syllable_grade {
            //println!("{:?}", syllable);
            if is_next_vowel {
                is_next_vowel = Self::decide_next_selection(rng, probability_of_vowel);
                if is_next_double {
                    is_next_double = Self::decide_next_selection(rng, probability_of_double);
                    active_grades_set = &double_vowels;
                    select_syllable_part(rng, active_grades_set, &mut syllable, &mut syllable_grade);
                    println!("Selected double vowel {:?}", syllable);
                    continue;
                }
                active_grades_set = &vowels;
                select_syllable_part(rng, active_grades_set, &mut syllable, &mut syllable_grade);
                println!("Selected single vowel {:?}", syllable);
                continue;
            } else {
                is_next_vowel = Self::decide_next_selection(rng, probability_of_vowel);
                if is_next_double {
                    is_next_double = Self::decide_next_selection(rng, probability_of_double);
                    active_grades_set = &double_consonants;
                    select_syllable_part(rng, active_grades_set, &mut syllable, &mut syllable_grade);
                    println!("Selected double consonant {:?}", syllable);
                    continue;
                }
                active_grades_set = &consonants;
                select_syllable_part(rng, active_grades_set, &mut syllable, &mut syllable_grade);
                println!("Selected single consonant {:?}", syllable);
                continue;
            }

        }
        syllable
    }

    fn decide_next_selection(rng: &mut R, probability_of_vowel: f64) -> bool {
        rng.random_range(0.0..1.0) < probability_of_vowel
    }
}


#[cfg(test)]
mod tests {
    use rand::rngs::StdRng;
    use rand::SeedableRng;
    use super::*;

    #[derive(Debug, Clone, PartialEq)]
    struct DummyConfig;

    impl NameConfig for DummyConfig {
        fn name_splitter(&self) -> &str { " " }
        fn title_splitter(&self) -> &str { " " }
        fn parent_name_splitter(&self) -> &str { " " }
    }

    fn generate_dummy_name_prefs() -> NamePrefs {
        let vowels = GradedSet::new(vec!["a".into()], vec![0.6]).unwrap();
        let consonants = GradedSet::new(vec!["c".into()], vec![0.6]).unwrap();
        let double_vowels = GradedSet::new(vec!["aa".into()], vec![1.0]).unwrap();
        let double_consonants = GradedSet::new(vec!["bb".into()], vec![1.0]).unwrap();

        let prefs: NamePrefs = NamePrefs::new(
            vowels, consonants, double_vowels, double_consonants,
            4, 2.2, false);
        prefs
    }

    #[test]
    fn select_syllable_part_appends_symbol_and_grade() {
        let mut rng = StdRng::seed_from_u64(42);

        let set = GradedSet::new(vec!["ka".into()], vec![1.25]).unwrap();

        let mut out = String::new();
        let mut grade = 0.0;

        select_syllable_part(
            &mut rng,
            &set,
            &mut out,
            &mut grade,
        );

        assert_eq!(out, "ka");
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

        assert_eq!(syllable, "bbbbbb");
    }

    #[test]
    fn run_generator_returns_non_empty_string() {
        let rng = StdRng::seed_from_u64(42);

        let prefs = generate_dummy_name_prefs();

        let mut engine = NameGenEngine::new(rng, prefs, DummyConfig);

        let name = engine.run_generator();

        assert!(!name.is_empty());
    }
}