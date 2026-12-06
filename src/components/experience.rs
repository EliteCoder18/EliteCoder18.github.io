use leptos::prelude::*;

struct Role {
    date: &'static str,
    title: &'static str,
    context: &'static str,
    description: Option<&'static str>,
}

const ROLES: &[Role] = &[
    Role {
        date: "Sep 2026 – Present",
        title: "Developer Fellow",
        context: "Bitshala",
        description: Some(
            "Contribute to Bitcoin open-source infrastructure in Rust through Bitcoin Dev Kit and rust-esplora-client.",
        ),
    },
    Role {
        date: "May – Aug 2026",
        title: "Mentee at Bitcoin Dev Kit",
        context: "Summer of Bitcoin",
        description: Some(
            "Contributed CI automation and dependency testing for Bitcoin Dev Kit, helped fix no_std compatibility issues, and implemented asynchronous request pipelining for Esplora.",
        ),
    },
    Role {
        date: "2026",
        title: "Marketing Head",
        context: "Saturnalia TIET",
        description: Some(
            "Led corporate partnerships and secured ₹4 lakh in cash sponsorship and a ₹17 lakh in-kind partnership.",
        ),
    },
    Role {
        date: "Jun 2025 – May 2026",
        title: "Mentor",
        context: "Frosh TIET",
        description: Some(
            "Guided more than 4,000 first-year students, helped organize more than 25 events, and led sponsorship efforts.",
        ),
    },
    Role {
        date: "Sep – Nov 2025",
        title: "Core Member",
        context: "Saturnalia TIET",
        description: None,
    },
    Role {
        date: "Jan – Feb 2025",
        title: "Core Member",
        context: "URJA TIET",
        description: None,
    },
];

#[component]
pub fn Experience() -> impl IntoView {
    view! {
        <section id="experience" class="max-w-4xl mx-auto px-6 py-24">
            <div class="flex items-center gap-4 mb-16">
                <div class="h-px bg-zinc-800 flex-1"></div>
                <h2 class="text-2xl font-bold text-orange-500 uppercase tracking-widest">"// Execution_Log"</h2>
                <div class="h-px bg-zinc-800 flex-1"></div>
            </div>

            <div class="relative border-l border-zinc-800 ml-3 md:ml-6 space-y-12">
                {ROLES.iter().map(|entry| view! {
                    <div class="relative pl-8 md:pl-12 group">
                        // Timeline Dot
                        <div class="absolute -left-[5px] top-2 w-2.5 h-2.5 rounded-full bg-zinc-800 border border-zinc-950 group-hover:bg-orange-500 group-hover:shadow-[0_0_10px_rgba(249,115,22,0.6)] transition-all duration-300"></div>

                        // Content Card
                        <div class="flex flex-col sm:flex-row sm:justify-between sm:items-baseline mb-2">
                            <h3 class="text-xl font-bold text-white group-hover:text-orange-400 transition-colors">
                                {entry.title}
                            </h3>
                            <span class="font-mono text-xs text-zinc-500 border border-zinc-800 px-2 py-1 rounded mt-2 sm:mt-0">
                                {entry.date}
                            </span>
                        </div>

                        <div class="text-sm font-mono text-orange-500/80 mb-3">
                            "@" {entry.context}
                        </div>

                        {entry.description.map(|description| view! {
                            <p class="text-zinc-400 leading-relaxed text-sm max-w-2xl">
                                {description}
                            </p>
                        })}
                    </div>
                }).collect_view()}
            </div>
        </section>
    }
}
