use std::sync::Arc;

use topcoat::{
    Result,
    context::{Cx, context},
    router::{href, page},
    tailwind,
    view::{View, view},
};

use crate::{
    domain::{model::Account, service::Service},
    routes::{checking, savings},
    ui::components::{checking_account_card, savings_account_card},
};

#[page("/dashboard")]
async fn dashboard(cx: &Cx) -> Result<impl View> {
    let service = context::<Arc<Service>>(cx);
    let Some(user) = service
        .login("Jason Duval")
        .await
        .map_err(std::io::Error::other)?
    else {
        return Err(std::io::Error::other("User not found").into());
    };
    let accounts = service
        .get_user_accounts(user.id)
        .await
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
                        Account::Checking { balance, id } => {
                            <a href=(href!(checking::checking, checking::id: *id)) class="block">
                                checking_account_card(balance: balance)
                            </a>
                        }
                        Account::Savings { balance, goal, id } => {
                            <a href=(href!(savings::savings, savings::id: *id)) class="block">
                                savings_account_card(balance: balance, goal: goal)
                            </a>
                        }
                    }
                }
                </main>
            </body>
        </html>
    })
}
