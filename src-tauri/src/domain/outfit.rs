use uuid::Uuid;

use super::gender::Gender;

/// A costume that nods to someone of the sitcoms the names come from. There is a sprite for each.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Outfit(&'static str);

const CAST: [&str; 25] = [
    "michael", "dwight", "jim", "pam", "angela", "kevin", "stanley", "rachel", "monica", "phoebe",
    "joey", "chandler", "ross", "ted", "barney", "robin", "lily", "marshall", "jake", "amy",
    "rosa", "holt", "terry", "charles", "gina",
];

/// Who of the cast is a woman; the others are men.
const FEMALE_CAST: [&str; 10] = [
    "pam", "angela", "rachel", "monica", "phoebe", "robin", "lily", "amy", "rosa", "gina",
];

impl Outfit {
    pub fn parse(key: &str) -> Option<Self> {
        CAST.into_iter().find(|known| *known == key).map(Self)
    }

    pub fn key(self) -> &'static str {
        self.0
    }

    pub fn gender(self) -> Gender {
        match FEMALE_CAST.contains(&self.0) {
            true => Gender::Female,
            false => Gender::Male,
        }
    }

    /// Whoever has the name of a character dresses like one. The others get a costume by chance
    /// among the ones of their gender, always the same for the same id.
    pub fn picked_for(name: &str, id: Uuid, gender: Gender) -> Self {
        let first_name = name
            .split_whitespace()
            .next()
            .unwrap_or_default()
            .to_lowercase();
        if let Some(character) = Self::parse(&first_name) {
            return character;
        }
        let of_gender: Vec<&str> = CAST
            .into_iter()
            .filter(|key| Self(key).gender() == gender)
            .collect();
        // The first byte of the id already picks the voice.
        Self(of_gender[usize::from(id.as_bytes()[1]) % of_gender.len()])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dresses_like_the_character_of_the_same_name() {
        for name in ["Dwight", " dwight ", "Dwight 2"] {
            assert_eq!(
                Outfit::picked_for(name, Uuid::new_v4(), Gender::Female).key(),
                "dwight"
            );
        }
    }

    #[test]
    fn other_names_keep_a_costume_picked_by_chance() {
        let id = Uuid::new_v4();
        let same = |gender| Outfit::picked_for("Zeca", id, gender);
        assert_eq!(same(Gender::Male), same(Gender::Male));
        for gender in Gender::ALL {
            let picked: Vec<_> = (0..2000)
                .map(|_| Outfit::picked_for("Zeca", Uuid::new_v4(), gender))
                .collect();
            assert!(picked.iter().all(|outfit| outfit.gender() == gender));
            let expected = CAST.iter().filter(|key| Outfit(key).gender() == gender);
            assert!(
                expected
                    .into_iter()
                    .all(|key| picked.iter().any(|o| o.key() == *key))
            );
        }
    }
}
