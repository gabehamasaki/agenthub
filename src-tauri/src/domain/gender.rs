/// Whether a raccoon looks and sounds feminine or masculine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gender {
    Female,
    Male,
}

/// First names (lower case) of the sitcom characters that the app suggests and dresses like.
const FEMALE_NAMES: &[&str] = &[
    "pam", "angela", "kelly", "meredith", "erin", "phyllis", "rachel", "monica", "phoebe", "robin",
    "lily", "amy", "rosa", "gina",
];

const MALE_NAMES: &[&str] = &[
    "michael",
    "dwight",
    "jim",
    "kevin",
    "oscar",
    "stanley",
    "creed",
    "ryan",
    "toby",
    "andy",
    "darryl",
    "joey",
    "chandler",
    "ross",
    "gunther",
    "ted",
    "barney",
    "marshall",
    "jake",
    "holt",
    "terry",
    "charles",
    "hitchcock",
    "scully",
];

/// Portuguese and English names that end in "a" but are masculine.
const MALE_NAMES_ENDING_IN_A: &[&str] = &["luca", "joshua", "elias", "mukhtar", "jonah", "noah"];

impl Gender {
    pub const ALL: [Gender; 2] = [Gender::Female, Gender::Male];

    /// Best guess from the first name: a known one, else the ending ("a" is feminine). It only
    /// sets the starting value at hire, which the user can change in the profile.
    pub fn guess_from_name(name: &str) -> Self {
        let first_name = name
            .split_whitespace()
            .next()
            .unwrap_or_default()
            .to_lowercase();
        if FEMALE_NAMES.contains(&first_name.as_str()) {
            return Gender::Female;
        }
        if MALE_NAMES.contains(&first_name.as_str()) {
            return Gender::Male;
        }
        let ends_feminine =
            first_name.ends_with('a') && !MALE_NAMES_ENDING_IN_A.contains(&first_name.as_str());
        if ends_feminine || first_name.ends_with("ine") || first_name.ends_with("elle") {
            return Gender::Female;
        }
        Gender::Male
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_the_sitcom_names() {
        assert_eq!(Gender::guess_from_name("Pam"), Gender::Female);
        assert_eq!(Gender::guess_from_name(" robin 2"), Gender::Female);
        assert_eq!(Gender::guess_from_name("Ted"), Gender::Male);
    }

    #[test]
    fn guesses_other_names_by_ending() {
        assert_eq!(Gender::guess_from_name("Mariana"), Gender::Female);
        assert_eq!(Gender::guess_from_name("Caroline"), Gender::Female);
        assert_eq!(Gender::guess_from_name("Zeca"), Gender::Female);
        assert_eq!(Gender::guess_from_name("Luca"), Gender::Male);
        assert_eq!(Gender::guess_from_name("Rafael"), Gender::Male);
    }
}
