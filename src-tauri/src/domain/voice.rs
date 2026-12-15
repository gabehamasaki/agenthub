use super::gender::Gender;

/// A Portuguese voice that the speech engine knows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Speaker {
    Cadu,
    Faber,
    Jeff,
    Edresson,
}

impl Speaker {
    pub const ALL: [Speaker; 4] = [
        Speaker::Cadu,
        Speaker::Faber,
        Speaker::Jeff,
        Speaker::Edresson,
    ];
}

/// How an agent sounds: a speaker, raised or lowered so that raccoons do not all sound alike.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Voice {
    Cadu,
    CaduHigh,
    Faber,
    FaberHigh,
    Jeff,
    JeffLow,
    Edresson,
    EdressonHigh,
}

impl Voice {
    pub const ALL: [Voice; 8] = [
        Voice::Cadu,
        Voice::CaduHigh,
        Voice::Faber,
        Voice::FaberHigh,
        Voice::Jeff,
        Voice::JeffLow,
        Voice::Edresson,
        Voice::EdressonHigh,
    ];

    /// The speakers are all men, so the feminine voices are the raised ones.
    pub fn gender(self) -> Gender {
        match self {
            Voice::CaduHigh | Voice::FaberHigh | Voice::EdressonHigh => Gender::Female,
            Voice::Cadu | Voice::Faber | Voice::Jeff | Voice::JeffLow | Voice::Edresson => {
                Gender::Male
            }
        }
    }

    /// One of the voices of that gender, always the same for the same seed.
    pub fn picked_for(gender: Gender, seed: u8) -> Self {
        let of_gender: Vec<Voice> = Self::ALL
            .into_iter()
            .filter(|voice| voice.gender() == gender)
            .collect();
        of_gender[usize::from(seed) % of_gender.len()]
    }

    pub fn speaker(self) -> Speaker {
        match self {
            Voice::Cadu | Voice::CaduHigh => Speaker::Cadu,
            Voice::Faber | Voice::FaberHigh => Speaker::Faber,
            Voice::Jeff | Voice::JeffLow => Speaker::Jeff,
            Voice::Edresson | Voice::EdressonHigh => Speaker::Edresson,
        }
    }

    /// 100 keeps the speaker's pitch.
    pub fn pitch_percent(self) -> u32 {
        match self {
            Voice::CaduHigh => 122,
            Voice::FaberHigh => 128,
            Voice::JeffLow => 88,
            Voice::EdressonHigh => 125,
            Voice::Cadu | Voice::Faber | Voice::Jeff | Voice::Edresson => 100,
        }
    }
}
