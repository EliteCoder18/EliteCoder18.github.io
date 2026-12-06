use leptos::prelude::*;

#[component]
pub fn Footer() -> impl IntoView {
    let links = [
        ("GitHub", "https://github.com/EliteCoder18"),
        ("LinkedIn", "https://www.linkedin.com/in/rishitmodi"),
        ("Email", "mailto:rishitmodi338@gmail.com"),
    ];

    view! {
        <footer class="bg-black/80 font-mono text-sm text-zinc-300">
            <div class="max-w-6xl mx-auto px-6 py-10 flex flex-wrap justify-between gap-6">
                <div>
                    <p class="font-bold text-zinc-100">"© Rishit Modi"</p>
                    <p class="mt-2 text-xs text-zinc-400">"Built with Rust, Leptos, WebAssembly and Tailwind CSS."</p>
                </div>
                <ul aria-label="Social and contact links" class="flex flex-wrap items-center gap-5">
                    {links.into_iter().map(|(label, href)| view! {
                        <li>
                            <a href=href class="underline underline-offset-4 hover:text-orange-400">{label}</a>
                        </li>
                    }).collect_view()}
                </ul>
            </div>
        </footer>
    }
}
