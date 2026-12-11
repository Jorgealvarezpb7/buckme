use std::sync::Arc;

use topcoat::{
    Result, context::{Cx, context}, router::page, view::{View, component, view},
};

use crate::domain::service::Service;

#[page("/")]
async fn home(cx: &Cx) -> Result<impl View> {
    let service = context::<Arc<Service>>(cx);
    let user = service.login("Jason Duval").unwrap().unwrap();
    let id = user.id.to_string();
    Ok(view! {
        <!DOCTYPE html>
        <html>
            <body>
                hello(name: &id)
            </body>
        </html>
    })
}

#[component]
async fn hello(cx: &Cx, name: &str) -> Result<impl View> {
    Ok(view! {<h1>"Hello, " (name)"!"</h1>})
}
