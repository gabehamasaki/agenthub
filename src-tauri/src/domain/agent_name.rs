use uuid::Uuid;

/// From the sitcoms set in offices and among friends: The Office, Friends, How I Met Your Mother
/// and Brooklyn Nine-Nine.
const NAMES: &[&str] = &[
    "Michael",
    "Dwight",
    "Jim",
    "Pam",
    "Angela",
    "Kevin",
    "Oscar",
    "Stanley",
    "Phyllis",
    "Creed",
    "Kelly",
    "Ryan",
    "Toby",
    "Meredith",
    "Andy",
    "Erin",
    "Darryl",
    "Rachel",
    "Monica",
    "Phoebe",
    "Joey",
    "Chandler",
    "Ross",
    "Gunther",
    "Ted",
    "Barney",
    "Robin",
    "Lily",
    "Marshall",
    "Jake",
    "Amy",
    "Rosa",
    "Holt",
    "Terry",
    "Charles",
    "Gina",
    "Hitchcock",
    "Scully",
];

/// Picks a random name that nobody in `taken` has.
pub fn suggest_name(taken: &[&str]) -> String {
    let taken: Vec<String> = taken
        .iter()
        .map(|name| name.trim().to_lowercase())
        .collect();
    let is_free = |name: &String| !taken.contains(&name.to_lowercase());
    let mut free: Vec<String> = NAMES
        .iter()
        .map(ToString::to_string)
        .filter(is_free)
        .collect();
    let mut round = 2;
    while free.is_empty() {
        let numbered = NAMES.iter().map(|name| format!("{name} {round}"));
        free = numbered.filter(is_free).collect();
        round += 1;
    }
    // UUIDs already bring the randomness, so no other crate is needed.
    let index = Uuid::new_v4().as_u128() % free.len() as u128;
    free.swap_remove(index as usize)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn never_repeats_a_name_even_after_the_list_ends() {
        let mut team: Vec<String> = Vec::new();
        for _ in 0..NAMES.len() * 2 + 1 {
            let taken: Vec<&str> = team.iter().map(String::as_str).collect();
            let name = suggest_name(&taken);
            assert!(!team.contains(&name), "{name} repeated");
            team.push(name);
        }
        assert!(
            team[..NAMES.len()]
                .iter()
                .all(|name| NAMES.contains(&name.as_str()))
        );
    }

    #[test]
    fn ignores_case_and_spaces_of_names_the_user_typed() {
        let typed: Vec<String> = NAMES[1..]
            .iter()
            .map(|name| format!(" {} ", name.to_uppercase()))
            .collect();
        let taken: Vec<&str> = typed.iter().map(String::as_str).collect();
        assert_eq!(suggest_name(&taken), NAMES[0]);
    }
}
