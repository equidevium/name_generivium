use std::fmt::Debug;

pub trait Race: Clone + PartialEq {
    fn name(&self) -> &str;

    fn allowed_max_hierarchy(&self) -> Option<u32> {
        None // No limit by default
    }
}

pub trait CharacterType: Clone + PartialEq + Debug {
    fn hierarchy_level(&self) -> u32;

    fn can_ascend_to(&self, target: &Self) -> bool {
        target.hierarchy_level() == self.hierarchy_level() + 1
    }

    fn can_fall_to(&self, target: &Self) -> bool {
        target.hierarchy_level() + 1 == self.hierarchy_level()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum UnchangedReason {
    AlreadyAtPeak,
    AlreadyAtBottom,
    ProtectedByOrigin,
    RaceRestriction,
    InvalidTarget,
}

#[derive(Debug, Clone, PartialEq)]
pub enum TransitionResult<T: CharacterType> {
    Changed { from: T, to: T },
    Unchanged { current: T, reason: UnchangedReason },
}

impl<T: CharacterType> TransitionResult<T> {
    pub fn did_change(&self) -> bool {
        matches!(self, TransitionResult::Changed { .. })
    }

    pub fn current_type(&self) -> &T {
        match self {
            TransitionResult::Changed { to, .. } => to,
            TransitionResult::Unchanged { current, .. } => current,
        }
    }

    pub fn reason(&self) -> Option<&UnchangedReason> {
        match self {
            TransitionResult::Changed { .. } => None,
            TransitionResult::Unchanged { reason, .. } => Some(reason),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Character<T, R>
where
    T: CharacterType,
    R: Race,
{
    name: String,
    race: R,
    character_type: T,
    is_protected: bool,
}

impl<T, R> Character<T, R>
where
    T: CharacterType,
    R: Race,
{
    pub fn new(name: impl Into<String>, race: R, character_type: T) -> Self {
        Self {
            name: name.into(),
            race,
            character_type,
            is_protected: false,
        }
    }

    pub fn new_protected(name: impl Into<String>, race: R, character_type: T) -> Self {
        Self {
            name: name.into(),
            race,
            character_type,
            is_protected: true,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn race(&self) -> &R {
        &self.race
    }

    pub fn character_type(&self) -> &T {
        &self.character_type
    }

    pub fn is_protected(&self) -> bool {
        self.is_protected
    }

    pub fn transition_to(&mut self, target: T) -> TransitionResult<T> {
        let from = self.character_type.clone();
        let target_level = target.hierarchy_level();
        let current_level = from.hierarchy_level();

        // checking race restrictions
        if let Some(max) = self.race.allowed_max_hierarchy() {
            if target_level > max {
                return TransitionResult::Unchanged {
                    current: from,
                    reason: UnchangedReason::RaceRestriction,
                };
            }
        }

        // ascending behavior
        if target_level > current_level {
            if self.character_type.can_ascend_to(&target) {
                self.character_type = target.clone();
                TransitionResult::Changed { from, to: target }
            } else {
                TransitionResult::Unchanged {
                    current: from,
                    reason: UnchangedReason::AlreadyAtPeak,
                }
            }
        }
        // falling behavior
        else if target_level < current_level {
            if self.is_protected {
                TransitionResult::Unchanged {
                    current: from,
                    reason: UnchangedReason::ProtectedByOrigin,
                }
            } else if self.character_type.can_fall_to(&target) {
                self.character_type = target.clone();
                TransitionResult::Changed { from, to: target }
            } else {
                TransitionResult::Unchanged {
                    current: from,
                    reason: UnchangedReason::AlreadyAtBottom,
                }
            }
        }
        // remained at the same level
        else {
            TransitionResult::Unchanged {
                current: from,
                reason: UnchangedReason::InvalidTarget,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Minimal implementations just for testing - not part of public API
    #[derive(Debug, Clone, PartialEq)]
    enum TestType {
        Low,
        Mid,
        High,
    }

    impl CharacterType for TestType {
        fn hierarchy_level(&self) -> u32 {
            match self {
                TestType::Low => 0,
                TestType::Mid => 1,
                TestType::High => 2,
            }
        }
    }

    #[derive(Debug, Clone, PartialEq)]
    enum TestRace {
        Unlimited,
        CappedAtMid,
    }

    impl Race for TestRace {
        fn name(&self) -> &str {
            match self {
                TestRace::Unlimited => "Unlimited",
                TestRace::CappedAtMid => "Capped",
            }
        }

        fn allowed_max_hierarchy(&self) -> Option<u32> {
            match self {
                TestRace::Unlimited => None,
                TestRace::CappedAtMid => Some(1),
            }
        }
    }

    // === TransitionResult tests ===

    #[test]
    fn transition_result_did_change_returns_true_for_changed() {
        let result: TransitionResult<TestType> = TransitionResult::Changed {
            from: TestType::Low,
            to: TestType::Mid,
        };
        assert!(result.did_change());
    }

    #[test]
    fn transition_result_did_change_returns_false_for_unchanged() {
        let result: TransitionResult<TestType> = TransitionResult::Unchanged {
            current: TestType::Low,
            reason: UnchangedReason::AlreadyAtBottom,
        };
        assert!(!result.did_change());
    }

    #[test]
    fn transition_result_current_type_returns_to_when_changed() {
        let result: TransitionResult<TestType> = TransitionResult::Changed {
            from: TestType::Low,
            to: TestType::Mid,
        };
        assert_eq!(result.current_type(), &TestType::Mid);
    }

    #[test]
    fn transition_result_current_type_returns_current_when_unchanged() {
        let result: TransitionResult<TestType> = TransitionResult::Unchanged {
            current: TestType::High,
            reason: UnchangedReason::AlreadyAtPeak,
        };
        assert_eq!(result.current_type(), &TestType::High);
    }

    #[test]
    fn transition_result_reason_returns_none_for_changed() {
        let result: TransitionResult<TestType> = TransitionResult::Changed {
            from: TestType::Low,
            to: TestType::Mid,
        };
        assert!(result.reason().is_none());
    }

    #[test]
    fn transition_result_reason_returns_some_for_unchanged() {
        let result: TransitionResult<TestType> = TransitionResult::Unchanged {
            current: TestType::Low,
            reason: UnchangedReason::ProtectedByOrigin,
        };
        assert_eq!(result.reason(), Some(&UnchangedReason::ProtectedByOrigin));
    }

    // === Default trait implementation tests ===

    #[test]
    fn can_ascend_to_allows_single_level_jump() {
        let low = TestType::Low;
        let mid = TestType::Mid;
        assert!(low.can_ascend_to(&mid));
    }

    #[test]
    fn can_ascend_to_denies_multi_level_jump() {
        let low = TestType::Low;
        let high = TestType::High;
        assert!(!low.can_ascend_to(&high));
    }

    #[test]
    fn can_fall_to_allows_single_level_drop() {
        let mid = TestType::Mid;
        let low = TestType::Low;
        assert!(mid.can_fall_to(&low));
    }

    #[test]
    fn can_fall_to_denies_multi_level_drop() {
        let high = TestType::High;
        let low = TestType::Low;
        assert!(!high.can_fall_to(&low));
    }

    // === Character transition tests ===

    #[test]
    fn character_ascends_successfully() {
        let mut character = Character::new("Test", TestRace::Unlimited, TestType::Low);
        let result = character.transition_to(TestType::Mid);

        assert!(result.did_change());
        assert_eq!(character.character_type(), &TestType::Mid);
    }

    #[test]
    fn character_cannot_skip_levels_ascending() {
        let mut character = Character::new("Test", TestRace::Unlimited, TestType::Low);
        let result = character.transition_to(TestType::High);

        assert!(!result.did_change());
        assert_eq!(result.reason(), Some(&UnchangedReason::AlreadyAtPeak));
    }

    #[test]
    fn character_falls_successfully() {
        let mut character = Character::new("Test", TestRace::Unlimited, TestType::Mid);
        let result = character.transition_to(TestType::Low);

        assert!(result.did_change());
        assert_eq!(character.character_type(), &TestType::Low);
    }

    #[test]
    fn protected_character_cannot_fall() {
        let mut character = Character::new_protected("Test", TestRace::Unlimited, TestType::Mid);
        let result = character.transition_to(TestType::Low);

        assert!(!result.did_change());
        assert_eq!(result.reason(), Some(&UnchangedReason::ProtectedByOrigin));
    }

    #[test]
    fn race_restriction_prevents_ascension() {
        let mut character = Character::new("Test", TestRace::CappedAtMid, TestType::Mid);
        let result = character.transition_to(TestType::High);

        assert!(!result.did_change());
        assert_eq!(result.reason(), Some(&UnchangedReason::RaceRestriction));
    }

    #[test]
    fn transition_to_same_level_returns_invalid_target() {
        let mut character = Character::new("Test", TestRace::Unlimited, TestType::Mid);
        let result = character.transition_to(TestType::Mid);

        assert!(!result.did_change());
        assert_eq!(result.reason(), Some(&UnchangedReason::InvalidTarget));
    }
}
