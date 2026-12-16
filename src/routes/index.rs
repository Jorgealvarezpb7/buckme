use std::sync::Arc;

use topcoat::{
    Result,
    context::{Cx, context},
    router::page,
    view::{View, component, view},
};
use ulid::Ulid;

use crate::domain::service::Service;

#[page("/")]
async fn home(cx: &Cx) -> Result<impl View> {
    let service = context::<Arc<Service>>(cx);
    let user = service.login("Jason Duval").unwrap().unwrap();
    let id = user.id.to_string();
    let account_id = Ulid::from_string("01M9KD2NVPCGEP4140ZS9F74S4").unwrap();
    let account = service.get_account_by_id(account_id).unwrap().unwrap();
    let user_accounts = service.get_user_accounts(user.id).unwrap();
    

    Ok(view! {
        <!DOCTYPE html>
        <html>
            <body>
                (format!("{:#?}", user_accounts))
                hello(name: &id)
            </body>
        </html>
    })
}

#[component]
async fn hello(cx: &Cx, name: &str) -> Result<impl View> {
    Ok(view! {<h1>"Hello, " (name)"!"</h1>})
}
