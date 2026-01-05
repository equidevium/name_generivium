use name_generivium::base_character_structures;

#[cfg(test)]
mod base_character_structures_tests {
    use crate::base_character_structures::{
        Character, CharacterType as TypeTrait, Race, UnchangedReason,
    };

    #[derive(Debug, Clone, PartialEq)]
    enum CharacterType {
        Mortal,
        Immortal,
        Demigod,
        Eternal,
    }

    impl TypeTrait for CharacterType {
        fn hierarchy_level(&self) -> u32 {
            match self {
                CharacterType::Mortal => 0,
                CharacterType::Immortal => 1,
                CharacterType::Demigod => 2,
                CharacterType::Eternal => 3,
            }
        }
    }

    #[derive(Debug, Clone, PartialEq)]
    enum CharacterRace {
        Humans,
        Orcs,
        Elves,
        Dwarfs,
        Hive,
        Reptilians,
        Goblins,
        Trolls,
        Sheevas,
        Ethereals,
        VoidSpawns,
    }

    impl Race for CharacterRace {
        fn name(&self) -> &str {
            match self {
                CharacterRace::Humans => "Humans",
                CharacterRace::Orcs => "Orcs",
                CharacterRace::Elves => "Elves",
                CharacterRace::Dwarfs => "Dwarfs",
                CharacterRace::Hive => "Hive",
                CharacterRace::Reptilians => "Reptilians",
                CharacterRace::Goblins => "Goblins",
                CharacterRace::Trolls => "Trolls",
                CharacterRace::Sheevas => "Sheevas",
                CharacterRace::Ethereals => "Ethereals",
                CharacterRace::VoidSpawns => "VoidSpawns",
            }
        }

        fn allowed_max_hierarchy(&self) -> Option<u32> {
            match self {
                CharacterRace::Goblins => Some(2),
                _ => None,
            }
        }
    }

    #[test]
    fn test_character_creation_and_transitions() {
        let mut thrall: Character<CharacterType, CharacterRace> =
            Character::new("Thrall", CharacterRace::Orcs, CharacterType::Mortal);

        let result = thrall.transition_to(CharacterType::Immortal);
        println!("{:?}", result);

        // Goblin with race restriction
        let mut snaggletooth: Character<CharacterType, _> = Character::new(
            "Snaggletooth",
            CharacterRace::Goblins,
            CharacterType::Demigod,
        );

        // This will fail due to race restriction
        let result = snaggletooth.transition_to(CharacterType::Eternal);
        assert_eq!(result.reason(), Some(&UnchangedReason::RaceRestriction));
    }
}
