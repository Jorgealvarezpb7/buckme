use crate::domain::model::Goal;

pub fn goal_label(goal: &Goal) -> &'static str {
    match goal {
        Goal::BuckinBroke => "Buckin' Broke",
        Goal::BuckMeDry => "Buck Me Dry",
        Goal::BuckMeGold => "Buck Me Gold",
        Goal::BuckMePremium => "Buck Me Premium",
        Goal::RichAsBuck => "Rich as Buck",
        Goal::FinalOffshoreTier => "Final Offshore Tier",
    }
}
