use crate::config::Stats;

/// Lifetime goals shown in the About dialog. Keeping them as data (instead of
/// scattered `if counter > n` checks) makes the unlock rules easy to test.
pub struct Achievement {
    pub id: &'static str,
    pub title: &'static str,
    pub desc: &'static str,
    pub goal: Goal,
}

#[derive(Copy, Clone, Debug)]
pub enum Goal {
    Pats(u32),
    Pokes(u32),
    Flings(u32),
    BestFling(u32),
    FakeDeaths(u32),
    PlaySessions(u32),
    Affection(u32),
}

pub const ACHIEVEMENTS: &[Achievement] = &[
    Achievement {
        id: "first_pat",
        title: "摸头杀",
        desc: "第一次摸头",
        goal: Goal::Pats(1),
    },
    Achievement {
        id: "pat_50",
        title: "头都摸秃了",
        desc: "累计摸头 50 次",
        goal: Goal::Pats(50),
    },
    Achievement {
        id: "poke_100",
        title: "手欠晚期",
        desc: "累计戳 100 次",
        goal: Goal::Pokes(100),
    },
    Achievement {
        id: "fling_10",
        title: "空中飞宠",
        desc: "累计甩飞 10 次",
        goal: Goal::Flings(10),
    },
    Achievement {
        id: "fling_1500",
        title: "航天计划",
        desc: "单次甩飞 1500 像素",
        goal: Goal::BestFling(1500),
    },
    Achievement {
        id: "dead_5",
        title: "碰瓷专业户",
        desc: "累计装死 5 次",
        goal: Goal::FakeDeaths(5),
    },
    Achievement {
        id: "play_10",
        title: "逗宠人",
        desc: "累计陪玩 10 局",
        goal: Goal::PlaySessions(10),
    },
    Achievement {
        id: "love_100",
        title: "真香警告",
        desc: "任意角色好感度达到 100",
        goal: Goal::Affection(100),
    },
];

impl Goal {
    pub fn target(self) -> u32 {
        match self {
            Self::Pats(n)
            | Self::Pokes(n)
            | Self::Flings(n)
            | Self::BestFling(n)
            | Self::FakeDeaths(n)
            | Self::PlaySessions(n)
            | Self::Affection(n) => n,
        }
    }

    pub fn value(self, stats: &Stats, best_affection: u32) -> u32 {
        match self {
            Self::Pats(_) => stats.pats,
            Self::Pokes(_) => stats.pokes,
            Self::Flings(_) => stats.flings,
            Self::BestFling(_) => stats.best_fling,
            Self::FakeDeaths(_) => stats.fake_deaths,
            Self::PlaySessions(_) => stats.play_sessions,
            Self::Affection(_) => best_affection,
        }
    }
}

impl Achievement {
    pub fn unlocked(&self, stats: &Stats, best_affection: u32) -> bool {
        self.goal.value(stats, best_affection) >= self.goal.target()
    }
}

/// Achievements whose goal is met but which have not been recorded yet.
pub fn pending(stats: &Stats, best_affection: u32) -> Vec<&'static Achievement> {
    ACHIEVEMENTS
        .iter()
        .filter(|achievement| {
            achievement.unlocked(stats, best_affection) && !stats.has_achievement(achievement.id)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pending_only_returns_newly_met_goals() {
        let mut stats = Stats::default();
        assert!(pending(&stats, 0).is_empty());

        stats.pats = 1;
        let pending_ids: Vec<_> = pending(&stats, 0).iter().map(|a| a.id).collect();
        assert_eq!(pending_ids, vec!["first_pat"]);

        stats.unlock("first_pat");
        assert!(pending(&stats, 0).is_empty());
        assert!(pending(&stats, 100).iter().any(|a| a.id == "love_100"));
    }

    #[test]
    fn every_achievement_has_unique_id_and_text() {
        let mut ids = std::collections::HashSet::new();
        for achievement in ACHIEVEMENTS {
            assert!(
                ids.insert(achievement.id),
                "duplicate id {}",
                achievement.id
            );
            assert!(!achievement.title.is_empty());
            assert!(!achievement.desc.is_empty());
            assert!(achievement.goal.target() > 0);
        }
    }
}
