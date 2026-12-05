/// Affection turns into a small set of moods that colour the pet's behaviour
/// and speech. Thresholds are intentionally generous: pats are the main way to
/// raise affection, and a pet should not feel stuck at "grumpy" forever.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Mood {
    Grumpy,
    Chill,
    Fond,
    Clingy,
}

pub const CHILL_AT: u32 = 10;
pub const FOND_AT: u32 = 40;
pub const CLINGY_AT: u32 = 100;

pub fn mood_for(affection: u32) -> Mood {
    if affection >= CLINGY_AT {
        Mood::Clingy
    } else if affection >= FOND_AT {
        Mood::Fond
    } else if affection >= CHILL_AT {
        Mood::Chill
    } else {
        Mood::Grumpy
    }
}

impl Mood {
    pub fn label(self) -> &'static str {
        match self {
            Self::Grumpy => "嫌弃",
            Self::Chill => "还行",
            Self::Fond => "亲昵",
            Self::Clingy => "黏人",
        }
    }

    /// Affection shown next to the mood in the About dialog.
    pub fn is_clingy(self) -> bool {
        matches!(self, Self::Clingy)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thresholds_map_to_expected_moods() {
        assert_eq!(mood_for(0), Mood::Grumpy);
        assert_eq!(mood_for(9), Mood::Grumpy);
        assert_eq!(mood_for(10), Mood::Chill);
        assert_eq!(mood_for(39), Mood::Chill);
        assert_eq!(mood_for(40), Mood::Fond);
        assert_eq!(mood_for(99), Mood::Fond);
        assert_eq!(mood_for(100), Mood::Clingy);
        assert_eq!(mood_for(u32::MAX), Mood::Clingy);
    }

    #[test]
    fn labels_are_non_empty() {
        for mood in [Mood::Grumpy, Mood::Chill, Mood::Fond, Mood::Clingy] {
            assert!(!mood.label().is_empty());
        }
        assert!(Mood::Clingy.is_clingy());
        assert!(!Mood::Fond.is_clingy());
    }
}
