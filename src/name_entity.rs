use std::fmt::Debug;

pub trait NameConfig: Clone + PartialEq + Debug {
    fn name_splitter(&self) -> &str;
    fn title_splitter(&self) -> &str;
    fn parent_name_splitter(&self) -> &str;
}

pub trait NameFormatting: Clone + PartialEq + Debug {
    fn full_name(&self) -> String;
    fn full_name_with_title(&self) -> String;
    fn full_name_with_title_and_parent(&self) -> String;
}

#[derive(Debug, Clone, PartialEq)]
pub struct NameEntity<C: NameConfig> {
    first_name: String,
    second_name: String,
    title: String,
    parent_name: String,
    config: C,
}

impl<C: NameConfig> NameEntity<C> {
    pub fn new(first_name: String, second_name: String, config: C) -> Self {
        Self {
            first_name,
            second_name,
            title: String::new(),
            parent_name: String::new(),
            config,
        }
    }

    pub fn first_name(&self) -> &str {
        &self.first_name
    }

    pub fn second_name(&self) -> &str {
        &self.second_name
    }
}

impl<C: NameConfig> NameFormatting for NameEntity<C> {
    fn full_name(&self) -> String {
        let splitter = self.config.name_splitter();

        let mut result =
            String::with_capacity(self.first_name.len() + self.second_name.len() + splitter.len());

        result.push_str(&self.first_name);
        result.push_str(splitter);
        result.push_str(&self.second_name);

        result
    }

    fn full_name_with_title(&self) -> String {
        let name_splitter = self.config.name_splitter();
        let title_splitter = self.config.title_splitter();

        let mut result = String::with_capacity(
            self.first_name.len() + self.second_name.len() + self.title.len()
                + name_splitter.len() + title_splitter.len(),
        );

        result.push_str(&self.first_name);
        result.push_str(name_splitter);
        result.push_str(&self.second_name);
        result.push_str(title_splitter);
        result.push_str(&self.title);

        result
    }

    fn full_name_with_title_and_parent(&self) -> String {
        let splitter = self.config.parent_name_splitter();

        let mut result = String::with_capacity(
            self.first_name.len()
                + self.second_name.len()
                + self.title.len()
                + self.parent_name.len()
                + splitter.len() * 3,
        );

        result.push_str(&self.first_name);
        result.push_str(self.config.name_splitter());
        result.push_str(&self.second_name);

        result.push_str(self.config.title_splitter());
        result.push_str(&self.title);

        result.push_str(splitter);
        result.push_str(&self.parent_name);

        result
    }
}


#[cfg(test)]
mod tests {

    use super::*;

    #[derive(Debug, Clone, PartialEq)]
    struct DummyConfig;

    impl NameConfig for DummyConfig {
        fn name_splitter(&self) -> &str { " " }
        fn title_splitter(&self) -> &str { ", " }
        fn parent_name_splitter(&self) -> &str { " of " }
    }

    #[test]
    fn test_full_name() {
        let config = DummyConfig;
        let name = NameEntity::new("Alice".into(), "Smith".into(), config);

        assert_eq!(name.full_name(), "Alice Smith");
    }

    #[test]
    fn test_full_name_with_title() {
        let config = DummyConfig;
        let mut name = NameEntity::new("Alice".into(), "Smith".into(), config.clone());

        name.title = "PhD".into();

        assert_eq!(name.full_name_with_title(), "Alice Smith, PhD");
    }

    #[test]
    fn test_full_name_with_title_and_parent() {
        let config = DummyConfig;
        let mut name = NameEntity::new("Alice".into(), "Smith".into(), config);

        name.title = "PhD".into();
        name.parent_name = "Wonderland".into();

        assert_eq!(name.full_name_with_title_and_parent(), "Alice Smith, PhD of Wonderland");
    }

    #[test]
    fn test_first_and_second_name_accessors() {
        let config = DummyConfig;
        let name = NameEntity::new("Alice".into(), "Smith".into(), config);

        assert_eq!(name.first_name(), "Alice");
        assert_eq!(name.second_name(), "Smith");
    }

    #[derive(Debug, Clone, PartialEq)]
    struct OrcConfig;

    impl NameConfig for OrcConfig {
        fn name_splitter(&self) -> &str { "'" }
        fn title_splitter(&self) -> &str { " the " }
        fn parent_name_splitter(&self) -> &str { " son of " }
    }

    #[test]
    fn test_orc_name_formatting() {
        let config = OrcConfig;
        let mut name = NameEntity::new("Grom".into(), "ash".into(), config);

        assert_eq!(name.full_name(), "Grom'ash");

        name.title = "Destroyer".into();
        assert_eq!(name.full_name_with_title(), "Grom'ash the Destroyer");

        name.parent_name = "Hellscream".into();
        assert_eq!(name.full_name_with_title_and_parent(), "Grom'ash the Destroyer son of Hellscream");
    }

    #[derive(Debug, Clone, PartialEq)]
    pub struct FlexibleConfig {
        name_splitter: String,
        title_splitter: String,
        parent_name_splitter: String,
    }

    impl NameConfig for FlexibleConfig {
        fn name_splitter(&self) -> &str {
            &self.name_splitter.as_str()
        }

        fn title_splitter(&self) -> &str {
            &self.title_splitter.as_str()
        }

        fn parent_name_splitter(&self) -> &str {
            &self.parent_name_splitter.as_str()
        }
    }
}