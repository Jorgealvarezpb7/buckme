use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

use crate::{domain::model::Goal, ui::labels};

#[component]
pub async fn savings_account_card(cx: &Cx, balance: &f64, goal: &Goal) -> Result<impl View> {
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
