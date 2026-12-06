use leptos::prelude::*;

#[component]
pub fn BlockPit() -> impl IntoView {
    let core_skills = ["Rust", "Bitcoin", "Wasm", "Leptos", "Tokio"];

    view! {
        <section aria-labelledby="skills-title" class="relative overflow-hidden border-y border-zinc-800 bg-zinc-950/75 px-5 py-14 text-center">
            <h2 id="skills-title" class="text-lg font-bold uppercase tracking-widest text-orange-400">
                "// Core_Stack"
            </h2>

            <ul class="relative mx-auto mt-8 flex max-w-3xl flex-wrap items-center justify-center gap-4 sm:gap-6">
                {core_skills.into_iter().map(|skill| view! {
                    <li class="physics-block flex h-16 w-24 items-center justify-center rounded-lg border border-orange-500/50 bg-zinc-900 text-sm font-bold uppercase tracking-wide text-orange-300 sm:h-24 sm:w-24">
                        {skill}
                    </li>
                }).collect_view()}
            </ul>

            <p class="mt-8 text-sm leading-relaxed text-zinc-400">
                "Python · TypeScript · Git · Docker · Linux · GitHub Actions"
            </p>
        </section>
    }
}
