use rand::Rng;
use crate::graded_set::GradedSet;

pub fn select_syllable_part<'a, RN: Rng>(
    rng: &mut RN,
    selected_set: &'a GradedSet
) -> (&'a str, f32)
{
    let length = selected_set.len();
    let idx = rng.random_range(0..length);

    let part = selected_set.symbol(idx).unwrap();
    let part_grade = selected_set.grade(idx).unwrap();
    (part, part_grade)
}