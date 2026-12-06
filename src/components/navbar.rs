use leptos::prelude::*;

#[component]
pub fn Navbar() -> impl IntoView {
    let links = [
        ("#projects", "Work"),
        ("#experience", "Log"),
        ("#writing", "Writing"),
        ("#contact", "Contact"),
    ];

    view! {
        <header class="site-header">
            <nav aria-label="Navigation" class="section-shell navigation">
                <a href="#home" class="wordmark" aria-label="Rishit Modi home">
                    <span aria-hidden="true" class="wordmark-icon"></span>
                    <span>"Rishit Modi"</span>
                </a>
                <ul class="nav-links">
                    {links.into_iter().map(|(href, label)| view! {
                        <li><a href=href>{label}</a></li>
                    }).collect_view()}
                </ul>
                <a href="/resume.pdf" class="button button-outline nav-resume">
                    "Résumé"<span class="sr-only">" (PDF)"</span><span aria-hidden="true">"↗"</span>
                </a>
            </nav>
        </header>
    }
}
