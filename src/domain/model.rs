use std::{
    fmt::{self, Display},
    str::FromStr,
};

use chrono::{DateTime, Utc};
use ulid::Ulid;

use crate::routes::savings::savings;

#[derive(Clone, Debug)]
pub struct User {
    pub id: Ulid,
    pub name: String,
}

#[derive(Clone, Debug)]
pub enum Account {
    Savings { id: Ulid, balance: f64, goal: Goal },
    Checking { id: Ulid, balance: f64 },
}

#[derive(Clone, Debug)]
pub struct Transaction {
    id: Ulid,
    amount: f64,
    description: Option<String>,
    to_acc: Ulid,
    from_acc: Ulid,
    effective_at: DateTime<Utc>,
}

impl Account {
    pub fn balance(&self) -> f64 {
        match self {
            Account::Savings { balance, .. } | Account::Checking { balance, .. } => *balance,
        }
    }

    pub fn is_checking(&self) -> bool {
        match self {
            Account::Savings { .. } => false,
            Account::Checking { .. } => true,
        }
    }
}

#[derive(Clone, Debug, Copy)]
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

    pub fn from_balance(balance: f64) -> Goal {
        match balance {
            0. ..=5_000. => Goal::BuckinBroke,
            5_000. ..=10_000. => Goal::BuckMeDry,
            10_000. ..=100_000. => Goal::BuckMeGold,
            500_000. ..=1_000_000. => Goal::BuckMePremium,
            1_000_000. ..=2_000_000. => Goal::RichAsBuck,
            _ => Goal::FinalOffshoreTier,
        }
    }

    pub fn remaining(&self, balance: f64) -> f64 {
        (self.savings_goal() - balance).max(0.0)
    }
}

impl FromStr for Goal {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "buckin-broke" => Ok(Goal::BuckinBroke),
            "buck-me-dry" => Ok(Goal::BuckMeDry),
            "buck-me-gold" => Ok(Goal::BuckMeGold),
            "buck-me-premium" => Ok(Goal::BuckMePremium),
            "rich-as-buck" => Ok(Goal::RichAsBuck),
            "final-offshore-tier" => Ok(Goal::FinalOffshoreTier),
            _ => Err(String::from(
                "The provided string doesn't match a valid Goal",
            )),
        }
    }
}

impl Display for Goal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Goal::BuckinBroke => write!(f, "buckin-broke"),
            Goal::BuckMeDry => write!(f, "buck-me-dry"),
            Goal::BuckMeGold => write!(f, "buck-me-gold"),
            Goal::BuckMePremium => write!(f, "buck-me-premium"),
            Goal::RichAsBuck => write!(f, "rich-as-buck"),
            Goal::FinalOffshoreTier => write!(f, "final-offshore-tier"),
        }
    }
}
