use leptos::prelude::*;

#[component]
pub fn Footer() -> impl IntoView {
    let links = [
        ("GitHub", "https://github.com/EliteCoder18"),
        ("LinkedIn", "https://www.linkedin.com/in/rishitmodi"),
        ("Back to top", "#home"),
    ];

    view! {
        <footer class="site-footer">
            <div class="section-shell footer-layout">
                <div>
                    <p class="footer-name">"Rishit Modi"</p>
                    <p>"Built with Rust, Leptos, and WebAssembly."</p>
                </div>
                <ul aria-label="Footer links">
                    {links.into_iter().map(|(label, href)| view! {
                        <li><a href=href>{label}</a></li>
                    }).collect_view()}
                </ul>
            </div>
        </footer>
    }
}
