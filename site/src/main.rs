//! anything's site: what anything is for, and its manual rendered from
//! `manual/` by the trug-manual module and compiled in.

mod home;
mod manual;
mod route;

/// The site's own classes (`style/`), which `trug build` writes.
#[path = "style.rs"]
mod class;

pub const GITHUB: &str = "https://github.com/udoprog/anything";

pub const TITLE: &str = "anything: ask your terminal anything";

const ICON: &str = include_str!("../art/icon.svg");

use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use yew::prelude::*;

use sockel::{BrandLogo, Cluster, Gap, Justify};

use route::Route;

/// GitHub's logo, the owner's file for each theme, beside a label naming
/// GitHub.
fn github_logo() -> Html {
    html! {
        <BrandLogo src={class::Icon::GithubInvertocatBlack.url()}
            dark={class::Icon::GithubInvertocatWhite.url()} alt="" />
    }
}

fn current_route() -> Route {
    let hash = web_sys::window()
        .and_then(|w| w.location().hash().ok())
        .unwrap_or_default();
    Route::parse(&hash)
}

/// Names the page in the window's title and shows its anchor, else its top.
fn show(route: &Route) {
    let Some(window) = web_sys::window() else {
        return;
    };

    let document = window.document();

    if let Some(document) = &document {
        document.set_title(&route.title());
    }

    let target = route
        .anchor()
        .and_then(|id| document?.get_element_by_id(id));

    match target {
        Some(target) => target.scroll_into_view(),
        None => window.scroll_to_with_x_and_y(0.0, 0.0),
    }
}

#[function_component]
fn App() -> Html {
    let route = use_state(current_route);

    {
        let route = route.clone();

        use_effect_with((), move |()| {
            let listener = Closure::<dyn Fn()>::new(move || route.set(current_route()));
            let window = web_sys::window();

            if let Some(window) = &window {
                let _ = window.add_event_listener_with_callback(
                    "hashchange",
                    listener.as_ref().unchecked_ref(),
                );
            }

            move || {
                if let Some(window) = window {
                    let _ = window.remove_event_listener_with_callback(
                        "hashchange",
                        listener.as_ref().unchecked_ref(),
                    );
                }
            }
        });
    }

    use_effect_with((*route).clone(), show);

    let page = match &*route {
        Route::Home { .. } => html! { <home::Home /> },
        Route::Manual { page, .. } => html! {
            <sockel::Manual manual={manual::get()} route={AttrValue::from(page.clone())}
                class={class::MANUAL} />
        },
    };

    let in_manual = matches!(&*route, Route::Manual { .. });

    html! {
        <>
            <header class={class::BAR}>
                <Cluster justify={Justify::Between} class={class::BAR_INNER}>
                    <a href="#/" class={class::BRAND}>
                        { Html::from_html_unchecked(AttrValue::Static(ICON)) }
                        { "anything" }
                    </a>
                    <Cluster tag="nav" gap={Gap::Loose}>
                        <a href="#/manual/" class={class::BAR_LINK}
                            aria-current={in_manual.then_some("page")}>{ "Manual" }</a>
                        <a href="#install" class={class::BAR_LINK}>{ "Install" }</a>
                        <a href={GITHUB} class={class::BAR_LINK}>{ github_logo() }{ " GitHub" }</a>
                    </Cluster>
                </Cluster>
            </header>
            { page }
            <footer class={class::FOOTER}>
                <p><b>{ "anything" }</b>{ ": calculate everything and nothing with perfect precision." }</p>
                <Cluster gap={Gap::Loose} justify={Justify::Center}>
                    <a href="#/manual/">{ "Manual" }</a>
                    <a href={GITHUB}>{ github_logo() }{ " GitHub" }</a>
                    <a href={format!("{GITHUB}/releases")}>{ "Releases" }</a>
                    <span>{ "MIT or Apache-2.0" }</span>
                </Cluster>
            </footer>
        </>
    }
}

fn main() {
    // Built before the first render, which then fits in one of yew's frames: past its 16 ms
    // deadline yew paints before running effects, and a deep link would show the page's top
    // before scrolling to its heading.
    let _ = manual::get();
    yew::Renderer::<App>::new().render();
}
