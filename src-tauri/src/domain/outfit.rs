use uuid::Uuid;

/// A costume that nods to someone of the sitcoms the names come from. There is a sprite for each.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Outfit(&'static str);

const CAST: [&str; 25] = [
    "michael", "dwight", "jim", "pam", "angela", "kevin", "stanley", "rachel", "monica", "phoebe",
    "joey", "chandler", "ross", "ted", "barney", "robin", "lily", "marshall", "jake", "amy",
    "rosa", "holt", "terry", "charles", "gina",
];

impl Outfit {
    pub fn parse(key: &str) -> Option<Self> {
        CAST.into_iter().find(|known| *known == key).map(Self)
    }

    pub fn key(self) -> &'static str {
        self.0
    }

    /// Whoever has the name of a character dresses like one. The others get a costume by chance,
    /// always the same for the same id.
    pub fn picked_for(name: &str, id: Uuid) -> Self {
        let first_name = name
            .split_whitespace()
            .next()
            .unwrap_or_default()
            .to_lowercase();
        // The first byte of the id already picks the voice.
        let by_chance = usize::from(id.as_bytes()[1]) % CAST.len();
        Self::parse(&first_name).unwrap_or(Self(CAST[by_chance]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dresses_like_the_character_of_the_same_name() {
        for name in ["Dwight", " dwight ", "Dwight 2"] {
            assert_eq!(Outfit::picked_for(name, Uuid::new_v4()).key(), "dwight");
        }
    }

    #[test]
    fn other_names_keep_a_costume_picked_by_chance() {
        let id = Uuid::new_v4();
        assert_eq!(
            Outfit::picked_for("Zeca", id),
            Outfit::picked_for("Zeca", id)
        );
        let picked: Vec<_> = (0..2000)
            .map(|_| Outfit::picked_for("Zeca", Uuid::new_v4()).key())
            .collect();
        assert!(CAST.iter().all(|key| picked.contains(key)));
    }
}
