use std::sync::Arc;

use topcoat::{
    Result,
    context::{Cx, context},
    router::page,
    view::{View, component, view},
};
use ulid::Ulid;

use crate::domain::service::Service;

//hacer el login aqui.
#[page("/")]
async fn home(cx: &Cx) -> Result<impl View> {
    let service = context::<Arc<Service>>(cx);
    let user = service.login("Jason Duval").await.unwrap().unwrap();
    let id = user.id.to_string();

    // let account_id = Ulid::from_string("01M9KD2NVPCGEP4140ZS9F74S4").unwrap();
    // let account = service.get_account_by_id(account_id).unwrap().unwrap();
    // let user_accounts = service.get_user_accounts(user.id).unwrap();
    let sender_id = Ulid::from_string("01M9KD2FRDZZTMXN13F63AHHZR").unwrap();
    let recipient_id = Ulid::from_string("01M9KD2WK9J2EWPCRW8H8PE2PK").unwrap();
    let transfer = service.transfer(sender_id, recipient_id, 50.0).await;
    let accounts_after = service.get_user_accounts(user.id).await.unwrap();

    Ok(view! {
        <!DOCTYPE html>
        <html>
            <body>
                <h2>"Transfer result"</h2>
                <pre>(format!("{:?}", transfer))</pre>
                <h2>"Accounts after"</h2>
                <pre>(format!("{:#?}", accounts_after))</pre>
            </body>
        </html>
    })
}

#[component]
async fn hello(cx: &Cx, name: &str) -> Result<impl View> {
    Ok(view! {<h1>"Hello, " (name)"!"</h1>})
}
