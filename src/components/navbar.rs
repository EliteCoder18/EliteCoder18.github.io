use leptos::prelude::*;

#[component]
pub fn Navbar() -> impl IntoView {
    let links = [
        ("#projects", "Projects", "~/projects"),
        ("#experience", "Experience", "~/experience"),
        ("#contact", "Contact", "./contact.sh"),
    ];

    view! {
        <nav aria-label="Navigation" class="fixed top-0 left-0 w-full z-50 bg-zinc-950/95 backdrop-blur-md border-b border-zinc-800">
            <div class="max-w-7xl mx-auto px-2 sm:px-6 h-16 sm:h-20 flex justify-between items-center gap-2">
                <a href="#home" aria-label="Rishit Modi home" class="font-bold text-lg sm:text-xl text-white hover:text-orange-400 shrink-0">
                    "./rm"<span aria-hidden="true" class="text-orange-500">"_"</span>
                </a>

                <div class="flex items-center gap-2 sm:gap-7 text-xs sm:text-sm text-zinc-300">
                    {links.into_iter().map(|(href, mobile, desktop)| view! {
                        <a href=href class="inline-flex items-center min-h-11 hover:text-orange-400 transition-colors">
                            <span class="sm:hidden">{mobile}</span>
                            <span class="hidden sm:inline">{desktop}</span>
                        </a>
                    }).collect_view()}
                    <a
                        href="/resume.pdf"
                        class="inline-flex items-center min-h-11 px-2 sm:px-3 text-orange-300 border border-orange-500/50 hover:border-orange-500 hover:text-white transition-colors rounded-sm"
                    >
                        <span class="sm:hidden">"CV"</span>
                        <span class="hidden sm:inline">"cat resume.pdf"</span>
                        <span class="sr-only">" (PDF)"</span>
                    </a>
                </div>
            </div>
        </nav>
    }
}
