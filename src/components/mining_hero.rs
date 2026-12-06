use leptos::prelude::*;

#[component]
pub fn MiningHero() -> impl IntoView {
    view! {
        <div class="relative w-full max-w-5xl mx-auto px-0 sm:px-4">
            <header class="text-center mb-10">
                <h1 class="text-4xl sm:text-6xl lg:text-7xl font-bold text-zinc-100 tracking-tight mb-4">
                    "Hello, I'm "
                    <span class="whitespace-nowrap text-orange-400">"Rishit Modi"</span>
                </h1>
                <p class="text-lg sm:text-2xl font-bold text-zinc-200">
                    "Bitcoin open-source developer"
                </p>
                <p class="mx-auto mt-3 max-w-xl text-sm text-zinc-300 leading-relaxed">
                    "Building Bitcoin infrastructure in Rust. Bitshala Fellow and Summer of Bitcoin ’26 mentee at Bitcoin Dev Kit."
                </p>
            </header>

            <div class="relative max-w-2xl mx-auto rounded-xl shadow-2xl overflow-hidden border border-zinc-700 bg-zinc-900">
                <div class="bg-zinc-800 px-4 py-3 flex items-center justify-between border-b border-zinc-700">
                    <div aria-hidden="true" class="flex items-center gap-2">
                        <span class="w-3 h-3 rounded-full bg-red-400"></span>
                        <span class="w-3 h-3 rounded-full bg-amber-300"></span>
                        <span class="w-3 h-3 rounded-full bg-green-400"></span>
                    </div>
                    <span class="text-xs text-zinc-300">"profile.rs"</span>
                </div>

                <pre class="p-5 sm:p-8 whitespace-pre-wrap break-words text-xs sm:text-base leading-relaxed text-zinc-200"><code>
                    <span class="text-purple-300">"const "</span><span class="text-amber-200">"PROFILE"</span>": Developer = Developer {\n"
                    "    name: "<span class="text-green-300">"\"Rishit Modi\""</span>",\n"
                    "    stack: &["<span class="text-green-300">"\"Rust\", \"Bitcoin\", \"Wasm\""</span>"],\n"
                    "    focus: "<span class="text-green-300">"\"wallet infrastructure\""</span>",\n"
                    "};"<span aria-hidden="true" class="cursor-mine"></span>
                </code></pre>

                <div class="border-t border-zinc-700 bg-zinc-950 px-4 py-3 flex flex-wrap items-center gap-x-5 gap-y-3 text-xs sm:text-sm">
                    <a href="#projects" class="text-orange-300 hover:text-white underline underline-offset-4">"Explore projects"</a>
                    <a href="/resume.pdf" class="text-zinc-200 hover:text-white underline underline-offset-4">"Open résumé (PDF)"</a>
                </div>
            </div>
        </div>
    }
}
