use dioxus::prelude::*;

use articles_view::ArticlesView;
use core_logic::{dependencies::Dependencies, reddit::demo::DemoRedditApi};
use std::rc::Rc;
use std::sync::OnceLock;
use ui::Navbar;
use views::Blog;

mod articles_view;
mod views;

static BUILDER: OnceLock<fn() -> Dependencies> = OnceLock::new();
const MAIN_CSS: Asset = asset!("/assets/main.css");

pub fn buil_dependencies() -> Dependencies {
    let api = Rc::new(DemoRedditApi);
    Dependencies::new(api)
}

fn main() {
    let _ = BUILDER.set(buil_dependencies);
    dioxus::launch(App);
}

#[derive(Debug, Clone, Routable, PartialEq)]
#[rustfmt::skip]
enum Route {
    #[layout(MobileNavbar)]
    #[route("/")]
    ArticlesView {},
    #[route("/blog/:id")]
    Blog { id: i32 },
}

#[component]
fn App() -> Element {
    // Build cool things ✌️

    rsx! {
        // Global app resources
        document::Link { rel: "stylesheet", href: MAIN_CSS }

        Router::<Route> {}
    }
}

/// A mobile-specific Router around the shared `Navbar` component
/// which allows us to use the mobile-specific `Route` enum.
#[component]
fn MobileNavbar() -> Element {
    rsx! {
        Navbar {
            Link {
                to: Route::ArticlesView  {},
                "Home"
            }
            Link {
                to: Route::Blog { id: 1 },
                "Blog"
            }
        }

        Outlet::<Route> {}
    }
}
