use std::sync::Arc;

use topcoat::{
    Result,
    context::{Cx, context},
    router::page,
    tailwind,
    view::{View, component, view},
};

use crate::domain::{
    model::{Account, Goal},
    service::Service,
};
use crate::ui::labels;

#[page("/dashboard")]
async fn dashboard(cx: &Cx) -> Result<impl View> {
    let service = context::<Arc<Service>>(cx);
    let Some(user) = service
        .login("Jason Duval")
        .map_err(std::io::Error::other)?
    else {
        return Err(std::io::Error::other("Usuario no encontrado").into());
    };
    let accounts = service
        .get_user_accounts(user.id)
        .map_err(std::io::Error::other)?;

    Ok(view! {
        <!DOCTYPE html>
        <html>
            <head>
                <link rel="stylesheet" href=(tailwind::stylesheet!())>
            </head>
            <body class="min-h-screen bg-gray-100">
                <main class="mx-auto flex max-w-md flex-col gap-4 p-4">
                for account in &accounts {
                     match account {
                        Account::Checking { balance, .. } => {
                            checking_account_card(balance: balance)
                        }
                        Account::Savings { balance, goal, .. } => {
                            savings_account_card(balance: balance, goal: goal)
                        }
                    }
                }
                </main>
            </body>
        </html>
    })
}

#[component]
async fn savings_account_card(cx: &Cx, balance: &f64, goal: &Goal) -> Result<impl View> {
    Ok(view! {
        <div class="rounded-3xl bg-white p-4 shadow-lg">
                    <div class="h-40 rounded-2xl bg-gray-200"></div>
                    <p class="mt-4 text-center text-3xl font-bold text-purple-700">"$" (balance)</p>
                    <p class="mt-1 text-center text-sm text-gray-500">
                        "$" (goal.remaining(*balance)) " to next goal"
                    </p>
                    <div class="mt-3 rounded-full border border-gray-300 px-3 py-1 text-sm text-gray-600">
                        (labels::goal_label(goal))
                    </div>
                </div>
    })
}

#[component]
async fn checking_account_card(cx: &Cx, balance: &f64) -> Result<impl View> {
    Ok(view! {
        <div class="rounded-3xl border-2 border-purple-900 bg-linear-to-br from-purple-600 to-fuchsia-500 p-5 text-white shadow-lg">
            <p class="mt-8 text-right text-4xl font-bold">"$" (balance)</p>
            <div class="mt-4 rounded-full border border-white/40 px-3 py-1 text-sm">
                "Checking Account"
            </div>
        </div>
    })
}
