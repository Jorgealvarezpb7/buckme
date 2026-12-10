use topcoat::{
    Result,
    context::Cx,
    router::page,
    view::{View, component, view},
};

#[page("/")]
async fn home(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <!DOCTYPE html>
        <html>
            <body>
                hello(name: "World")
            </body>
        </html>
    })
}

#[component]
async fn hello(cx: &Cx, name: &str) -> Result<impl View> {
    Ok(view! {<h1>"Hello, " (name)"!"</h1>})
}
