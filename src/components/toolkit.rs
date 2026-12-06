use leptos::prelude::*;

#[component]
pub fn Toolkit() -> impl IntoView {
    let areas = [
        ("Bitcoin", "BDK · Bitcoin Core · PSBT · Miniscript"),
        ("Systems", "Rust · Tokio · WebAssembly · no_std"),
        ("Tooling", "Git · Linux · Docker · GitHub Actions"),
    ];

    view! {
        <section aria-labelledby="toolkit-title" class="section-shell toolkit-section">
            <h2 id="toolkit-title" class="eyebrow">"Toolkit"</h2>
            <dl>
                {areas.into_iter().map(|(group, tools)| view! {
                    <div>
                        <dt>{group}</dt>
                        <dd>{tools}</dd>
                    </div>
                }).collect_view()}
            </dl>
        </section>
    }
}
