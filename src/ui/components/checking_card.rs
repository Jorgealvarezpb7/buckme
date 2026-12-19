use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn checking_account_card(cx: &Cx, balance: &f64) -> Result<impl View> {
    Ok(view! {
        <div class="rounded-3xl border-2 border-purple-900 bg-linear-to-br from-purple-600 to-fuchsia-500 p-5 text-white shadow-lg">
            <p class="mt-8 text-right text-4xl font-bold">"$" (balance)</p>
            <div class="mt-4 rounded-full border border-white/40 px-3 py-1 text-sm">
                "Checking Account"
            </div>
        </div>
    })
}
