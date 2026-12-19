use std::sync::Arc;

use topcoat::{
    Result,
    context::{Cx, context},
    router::{
        error::{self, RouterErrorExt},
        page, path_param,
    },
    tailwind,
    view::{View, view},
};
use ulid::Ulid;

use crate::{
    domain::{model::Account, service::Service},
    ui::components::savings_account_card,
};

path_param!(pub id: Ulid else bad_request);
#[page("/savings/{id}")]
pub async fn savings(cx: &Cx) -> Result<impl View> {
    let service = context::<Arc<Service>>(cx);
    let id = *id(cx)?;

    let account = service
        .get_account_by_id(id)
        .map_err(std::io::Error::other)?
        .ok_or_not_found()?;

    let Account::Savings { balance, goal, .. } = account else {
        return Err(error::not_found().into());
    };

    Ok(view! {
        <!DOCTYPE html>
        <html>
            <head>
                <link rel="stylesheet" href=(tailwind::stylesheet!())>
            </head>
            <body class="min-h-screen bg-gray-100">
                <main class="mx-auto flex max-w-md flex-col gap-4 p-4">
                    savings_account_card(balance: &balance, goal: &goal)
                </main>
            </body>
        </html>
    })
}
