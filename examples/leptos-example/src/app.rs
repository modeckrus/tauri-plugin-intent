use leptos::task::spawn_local;
use leptos::{ev::SubmitEvent, prelude::*};
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"])]
    async fn invoke(cmd: &str, args: JsValue) -> JsValue;
}

#[derive(Serialize, Deserialize)]
struct GreetArgs<'a> {
    name: &'a str,
}

#[derive(Serialize, Deserialize)]
struct OpenIntentArgs {
    payload: OpenIntentPayload,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct OpenIntentPayload {
    action: String,
    data: Option<String>,
    category: Option<String>,
    mime_type: Option<String>,
    package_name: Option<String>,
    class_name: Option<String>,
    flags: Option<Vec<String>>,
    extras: Option<std::collections::HashMap<String, String>>,
}

#[derive(Serialize, Deserialize)]
struct OpenIntentResponse {
    success: bool,
    error: Option<String>,
}

#[component]
pub fn App() -> impl IntoView {
    let (name, set_name) = signal(String::new());
    let (greet_msg, set_greet_msg) = signal(String::new());
    let (phone_number, set_phone_number) = signal(String::new());
    let (url, set_url) = signal(String::new());
    let (intent_result, set_intent_result) = signal(String::new());

    let update_name = move |ev| {
        let v = event_target_value(&ev);
        set_name.set(v);
    };

    let update_phone_number = move |ev| {
        let v = event_target_value(&ev);
        set_phone_number.set(v);
    };

    let update_url = move |ev| {
        let v = event_target_value(&ev);
        set_url.set(v);
    };

    let greet = move |ev: SubmitEvent| {
        ev.prevent_default();
        spawn_local(async move {
            let name = name.get_untracked();
            if name.is_empty() {
                return;
            }

            let args = serde_wasm_bindgen::to_value(&GreetArgs { name: &name }).unwrap();
            let new_msg = invoke("greet", args).await.as_string().unwrap();
            set_greet_msg.set(new_msg);
        });
    };

    let open_phone_dialer = move |ev: SubmitEvent| {
        ev.prevent_default();
        spawn_local(async move {
            let number = phone_number.get_untracked();
            if number.is_empty() {
                return;
            }

            let payload = OpenIntentPayload {
                action: "android.intent.action.VIEW".to_string(),
                data: Some(format!("tel:{}", number)),
                category: None,
                mime_type: None,
                package_name: None,
                class_name: None,
                flags: None,
                extras: None,
            };

            let args = serde_wasm_bindgen::to_value(&OpenIntentArgs { payload }).unwrap();

            match serde_wasm_bindgen::from_value::<OpenIntentResponse>(
                invoke("plugin:intent|open_intent", args).await,
            ) {
                Ok(response) => {
                    if response.success {
                        set_intent_result.set("Phone dialer opened successfully!".to_string());
                    } else {
                        set_intent_result.set(format!(
                            "Error: {}",
                            response.error.unwrap_or("Unknown error".to_string())
                        ));
                    }
                }
                Err(e) => {
                    set_intent_result.set(format!("Failed to call intent: {:?}", e));
                }
            }
        });
    };

    let open_url = move |ev: SubmitEvent| {
        ev.prevent_default();
        spawn_local(async move {
            let url_value = url.get_untracked();
            if url_value.is_empty() {
                return;
            }

            let payload = OpenIntentPayload {
                action: "android.intent.action.VIEW".to_string(),
                data: Some(url_value),
                category: None,
                mime_type: None,
                package_name: None,
                class_name: None,
                flags: None,
                extras: None,
            };

            let args = serde_wasm_bindgen::to_value(&OpenIntentArgs { payload }).unwrap();

            match serde_wasm_bindgen::from_value::<OpenIntentResponse>(
                invoke("plugin:intent|open_intent", args).await,
            ) {
                Ok(response) => {
                    if response.success {
                        set_intent_result.set("URL opened successfully!".to_string());
                    } else {
                        set_intent_result.set(format!(
                            "Error: {}",
                            response.error.unwrap_or("Unknown error".to_string())
                        ));
                    }
                }
                Err(e) => {
                    set_intent_result.set(format!("Failed to call intent: {:?}", e));
                }
            }
        });
    };

    let send_email = move |_ev: leptos::ev::MouseEvent| {
        spawn_local(async move {
            // Simple email intent using mailto: scheme
            let payload = OpenIntentPayload {
                action: "android.intent.action.VIEW".to_string(),
                data: Some("mailto:test@example.com?subject=Hello%20from%20Tauri&body=This%20is%20a%20test%20email".to_string()),
                category: None,
                mime_type: None,
                package_name: None,
                class_name: None,
                flags: None,
                extras: None,
            };

            let args = serde_wasm_bindgen::to_value(&OpenIntentArgs { payload }).unwrap();

            match serde_wasm_bindgen::from_value::<OpenIntentResponse>(
                invoke("plugin:intent|open_intent", args).await,
            ) {
                Ok(response) => {
                    if response.success {
                        set_intent_result.set("Email app opened successfully!".to_string());
                    } else {
                        set_intent_result.set(format!(
                            "Error: {}",
                            response.error.unwrap_or("Unknown error".to_string())
                        ));
                    }
                }
                Err(e) => {
                    set_intent_result.set(format!("Failed to call intent: {:?}", e));
                }
            }
        });
    };

    view! {
        <main class="container">
            <h1>"Tauri Intent Plugin Example"</h1>

            <div class="row">
                <a href="https://tauri.app" target="_blank">
                    <img src="public/tauri.svg" class="logo tauri" alt="Tauri logo"/>
                </a>
                <a href="https://docs.rs/leptos/" target="_blank">
                    <img src="public/leptos.svg" class="logo leptos" alt="Leptos logo"/>
                </a>
            </div>

            <div class="section">
                <h2>"Traditional Greeting"</h2>
                <form class="row" on:submit=greet>
                    <input
                        id="greet-input"
                        placeholder="Enter a name..."
                        on:input=update_name
                    />
                    <button type="submit">"Greet"</button>
                </form>
                <p>{ move || greet_msg.get() }</p>
            </div>

            <div class="section">
                <h2>"Intent Examples"</h2>

                <div class="intent-section">
                    <h3>"Phone Dialer"</h3>
                    <p>"Open the phone dialer with a specific number (tel: intent)"</p>
                    <form class="row" on:submit=open_phone_dialer>
                        <input
                            placeholder="Enter phone number..."
                            on:input=update_phone_number
                        />
                        <button type="submit">"Open Dialer"</button>
                    </form>
                </div>

                <div class="intent-section">
                    <h3>"Open URL"</h3>
                    <p>"Open a URL in the default browser or app"</p>
                    <form class="row" on:submit=open_url>
                        <input
                            placeholder="Enter URL..."
                            on:input=update_url
                        />
                        <button type="submit">"Open URL"</button>
                    </form>
                </div>

                <div class="intent-section">
                    <h3>"Send Email"</h3>
                    <p>"Open the email app with pre-filled content"</p>
                    <button on:click=send_email>"Send Test Email"</button>
                </div>

                <div class="result">
                    <p>{ move || intent_result.get() }</p>
                </div>
            </div>
        </main>
    }
}
