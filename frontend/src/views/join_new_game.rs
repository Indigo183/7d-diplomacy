use crate::client;

use dioxus::prelude::*;

const PLACEHOLDER_LINK: &'static str = "http://localhost:9090/";

const THROBBER: Asset = asset!("/assets/styling/throbber.css"); //OwO
const HEADER_SVG: Asset = asset!("/assets/header.svg");

/// The menu for joining a new game remotely.
#[component]
pub fn JoinNewGame() -> Element {
    let mut game_link = use_signal(|| String::new());

    let mut is_loading = use_signal::<bool>(|| false);
    let mut err = use_signal::<Option<String>>(|| None);

    rsx! {
        document::Link { rel: "stylesheet", href: THROBBER }
        div { class: "menu",
            onmousedown: move |_| err.set(None),
            onkeydown: move |_| err.set(None),
            img { src: HEADER_SVG, id: "header" }
            div { class: "menu-options",
                if is_loading() {
                    span { class: "loader" }
                } else {
                    input { class: "m-auto hover:bg-gray-800 rounded-[10] flex justify-between w-[90vw] py-2 border",
                        placeholder: PLACEHOLDER_LINK,
                        oninput: move |event| game_link.set(event.value()),
                        onkeydown: move |event| async move {
                            if event.key() == Key::Enter {
                                is_loading.set(true);

                                let result = async {
                                    let game_link = game_link();
                                    let game_link = match &*game_link { // force deref for type reasons
                                        "" => PLACEHOLDER_LINK,
                                        x => x,
                                    };
                                    client::get_game_names_with_variants(game_link.parse()?).await
                                }.await;

                                match result {
                                    Ok(games) => { use_navigator().push("yo"); },
                                    Err(e) => { err.set(Some(e.to_string())); },
                                }

                                is_loading.set(false);
                            }
                        },
                    }

                    if let Some(e) = err() {
                        p { class: "text-red-600",
                            "ERROR: {e}"
                        }
                    }
                }
            }
        }
    }
}
