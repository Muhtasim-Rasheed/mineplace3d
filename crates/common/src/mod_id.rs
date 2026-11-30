#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ModId {
    pub name: String,
    pub version: String,
}

impl ModId {
    pub fn is_valid(&self) -> bool {
        let mut chars = self.name.chars();
        let valid_first = match chars.next() {
            Some(c) => c.is_alphabetic() || c == '_' || c == '-',
            None => false,
        };
        let valid = valid_first && chars.all(|c| c.is_alphanumeric() || c == '_' || c == '-');

        valid
    }
}

impl std::fmt::Display for ModId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}@{}", self.name, self.version)
    }
}
