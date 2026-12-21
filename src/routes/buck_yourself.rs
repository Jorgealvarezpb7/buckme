use std::sync::Arc;

use topcoat::{
    Result,
    context::{Cx, context},
    router::{page, path_param},
    view::{View, view},
};
use ulid::Ulid;

use crate::domain::service::Service;

path_param!(pub id: Ulid else bad_request);

#[page("/accounts/{id}/buck-yourself")]
pub async fn buck_yourself(cx: &Cx) -> Result<impl View> {
    let service = context::<Arc<Service>>(cx);
    let id = *id(cx)?;

    Ok(view! {
        <h1>"Buck Yourself"</h1>
        <p>(id.to_string())</p>
    })
}
