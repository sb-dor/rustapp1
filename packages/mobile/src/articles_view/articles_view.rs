use core_logic::dependencies::Dependencies;
use dioxus::prelude::*;

#[component]
pub fn ArticlesView() -> Element {
    let deps = use_context::<Dependencies>();
    // let ArticleSig(state) = use_context::<ArticleSig>();

    // let st = state.read().clone();
    // let data = st.data().clone();
    // let ready = data.id == id;
    // let retry_id = id.clone();
    // let now = deps.clock.now_utc();

    rsx! {}
}
