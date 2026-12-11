use ulid::Ulid;

#[derive(Clone, Debug)]
pub struct User {
    pub id: Ulid,
    pub name: String,
    // accounts: Vec<Account>,
}

#[derive(Clone, Debug)]
pub enum Account {
    Savings { id: Ulid, balance: f64, goal: Goal },
    Checking { id: Ulid, balance: f64 },
}

#[derive(Clone, Debug)]
pub enum Goal {
    BuckinBroke,
    BuckMeDry,
    BuckMeGold,
    BuckMePremium,
    RichAsBuck,
    FinalOffshoreTier,
}

impl Goal {
    pub fn savings_goal(self) -> f64 {
        match self {
            Goal::BuckinBroke => 5_000.,
            Goal::BuckMeDry => 10_000.,
            Goal::BuckMeGold => 100_000.,
            Goal::BuckMePremium => 500_000.,
            Goal::RichAsBuck => 1_000_000.,
            Goal::FinalOffshoreTier => 2_000_000.,
        }
    }
}
