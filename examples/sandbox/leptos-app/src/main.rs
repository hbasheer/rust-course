use leptos::prelude::*;

#[component]
fn Counter(initial: i32) -> impl IntoView {
    let (count, set_count) = signal(initial); // reactive state
    view! {
        <button on:click=move |_| set_count.update(|n| *n += 1)>
            "Clicked " {count} " times"
        </button>
    }
}

#[component]
fn TodoList(items: Vec<&'static str>) -> impl IntoView {
    view! {
        <ul>
            {items.into_iter().map(|item| view! { <li>{item}</li> }).collect_view()}
        </ul>
    }
}

#[component]
fn App() -> impl IntoView {
    view! {
        <main>
            <h1>"Leptos on the server"</h1>
            <Counter initial=3/>
            <TodoList items=vec!["learn signals", "write components"]/>
        </main>
    }
}

fn main() {
    let owner = Owner::new(); // reactive scope for signals
    owner.set();
    let html = view! { <App/> }.to_html(); // server-side rendering to a string
    println!("{html}");
}
