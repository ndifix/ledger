use dioxus::prelude::*;

#[derive(Debug, Clone, Routable, PartialEq)]
#[rustfmt::skip]
enum Route {
    #[layout(Navbar)]
    #[route("/")]
    Home {},
    #[route("/blog/:id")]
    Blog { id: i32 },
    #[route("/settle")]
    Settle {},
}

const FAVICON: Asset = asset!("/assets/favicon.ico");
const MAIN_CSS: Asset = asset!("/assets/main.css");
const HEADER_SVG: Asset = asset!("/assets/header.svg");
const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        document::Link { rel: "icon", href: FAVICON }
        document::Link { rel: "stylesheet", href: MAIN_CSS }
        document::Link { rel: "stylesheet", href: TAILWIND_CSS }
        Router::<Route> {}
    }
}

#[component]
pub fn Hero() -> Element {
    rsx! {
        div {
            id: "hero",
            img { src: HEADER_SVG, id: "header" }
            div { id: "links",
                a { href: "https://dioxuslabs.com/learn/0.7/", "📚 Learn Dioxus" }
                a { href: "https://dioxuslabs.com/awesome", "🚀 Awesome Dioxus" }
                a { href: "https://github.com/dioxus-community/", "📡 Community Libraries" }
                a { href: "https://github.com/DioxusLabs/sdk", "⚙️ Dioxus Development Kit" }
                a { href: "https://marketplace.visualstudio.com/items?itemName=DioxusLabs.dioxus", "💫 VSCode Extension" }
                a { href: "https://discord.gg/XgGxMSkvUM", "👋 Community Discord" }
            }
        }
    }
}

/// Home page
#[component]
fn Home() -> Element {
    let mut accounts_resource = use_resource(move || async {
        if let Ok(response) = reqwest::get("http://127.0.0.1:3000/api/accounts").await {
            if let Ok(accounts) = response.json::<shared::AccountNames>().await {
                return Some(accounts);
            }
        }
        None
    });

    let mut new_account_name = use_signal(|| String::new());
    let add_account = move |_| async move {
        let name = new_account_name.read().clone();
        if name.is_empty() {
            return;
        }

        let client = reqwest::Client::new();
        let res = client
            .post("http://127.0.0.1:3000/api/accounts")
            .json(&name)
            .send()
            .await;

        if res.is_ok() {
            new_account_name.set(String::new());
            accounts_resource.restart();
        }
    };

    rsx! {
        //Hero {}

        // 入力フォーム
        div { class: "flex gap-2 mb-6",
            input {
                class: "border p-2 rounded flex-1",
                value: "{new_account_name}",
                placeholder: "新しい勘定科目...",
                oninput: move |evt| new_account_name.set(evt.value()),
            }
            button {
                class: "bg-blue-500 text-white px-4 py-2 rounded hover:bg-blue-600",
                onclick: add_account,
                "Add Account"
            }
        }

        match &*accounts_resource.value().read_unchecked() {
            Some(Some(accounts)) => rsx! {
                div {
                    id: "accounts",
                    h2 { "Accounts:" }
                    ul {
                        for entry in &accounts.entries {
                            li { "{entry.name}" }
                        }
                    }
                }
            },
            _ => rsx! {
                div { "Loading accounts..." }
            },
        }
    }
}

/// Blog page
#[component]
pub fn Blog(id: i32) -> Element {
    rsx! {
        div {
            id: "blog",

            // Content
            h1 { "This is blog #{id}!" }
            p { "In blog #{id}, we show how the Dioxus router works and how URL parameters can be passed as props to our route components." }

            // Navigation links
            Link {
                to: Route::Blog { id: id - 1 },
                "Previous"
            }
            span { " <---> " }
            Link {
                to: Route::Blog { id: id + 1 },
                "Next"
            }
        }
    }
}

#[component]
pub fn Settle() -> Element {
    rsx! {
        div {
            id: "settle",
            h1 { "月次決算" }
        }
    }
}

/// Shared navbar component.
#[component]
fn Navbar() -> Element {
    rsx! {
        div {
            id: "navbar",
            Link {
                to: Route::Home {},
                "Home"
            }
            Link {
                to: Route::Blog { id: 1 },
                "Blog"
            }
            Link {
                to: Route::Settle {},
                "月次決算"
            }
        }
        Outlet::<Route> {}
    }
}
