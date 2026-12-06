use leptos::mount::mount_to_body;
use leptos::prelude::*;

#[component]
fn App() -> impl IntoView {
    let (count, set_count) = signal(0);

    let increate = move |_| {
        let value = count.with(|v| v + 1);
        set_count.update(|v| *v = value);
    };
    let double_count = move || count.get() * 2;

    view! {
        <button on:click=increate>"Click me"</button>
        <p>"Simple count: " {count}</p>
        <ProgressBar value=count max=50 />
        <p>"Double count: " {double_count}</p>
        <ProgressBar value=double_count />

    }
}

fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(App);
}

#[component]
fn ProgressBar(
    #[prop(into)]
    value: Signal<i32>,
    #[prop(optional, default=100)]
    max: u8
)-> impl IntoView {
    view! {
        <progress max=max value=value />
        <br />
    }
}