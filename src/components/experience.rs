use leptos::prelude::*;

struct Role {
    title: &'static str,
    org: &'static str,
    date: &'static str,
    desc: &'static str,
    links: &'static [(&'static str, &'static str)],
}

#[component]
pub fn Experience() -> impl IntoView {
    let history = [
        Role {
            title: "Developer Fellow",
            org: "Bitshala Fellowship · Bitcoin Dev Kit",
            date: "Sep 2026 – Present",
            desc: "Work on Rust dependency compatibility and no_std builds in Bitcoin Dev Kit. Backported a Serde feature fix and proposed opt-in structured HTTP logging with tests for retry behavior and sensitive-data omission.",
            links: &[
                (
                    "Merged no_std backport",
                    "https://github.com/bitcoindevkit/bdk/pull/2466",
                ),
                (
                    "Structured logging proposal",
                    "https://github.com/bitcoindevkit/rust-esplora-client/pull/253",
                ),
            ],
        },
        Role {
            title: "Developer Mentee",
            org: "Summer of Bitcoin 2026 · Bitcoin Dev Kit",
            date: "May – Aug 2026",
            desc: "Implemented async GET request pipelining in the Esplora client and traced a no_std dependency failure to a Serde feature configuration in rust-miniscript. Also tested wallet persistence across releases and fixed a coin-selection ordering bug.",
            links: &[
                (
                    "Merged HTTP pipelining",
                    "https://github.com/bitcoindevkit/rust-esplora-client/pull/245",
                ),
                (
                    "Merged rust-miniscript fix",
                    "https://github.com/rust-bitcoin/rust-miniscript/pull/987",
                ),
                (
                    "Mempool client proposal",
                    "https://github.com/bitcoindevkit/rust-esplora-client/pull/238",
                ),
                (
                    "Summer of Bitcoin write-up",
                    "https://blog.summerofbitcoin.org/from-a-500-hackathon-to-bitcoin-open-source/",
                ),
            ],
        },
        Role {
            title: "Marketing Head",
            org: "Saturnalia · Thapar Institute",
            date: "2026",
            desc: "Led corporate partnerships for the techno-cultural festival and secured ₹4 lakh in cash sponsorship and a ₹17 lakh in-kind partnership.",
            links: &[],
        },
        Role {
            title: "Frosh Coordinator",
            org: "Thapar Institute",
            date: "2025",
            desc: "Coordinated 26+ orientation events for 4,000+ incoming students.",
            links: &[],
        },
        Role {
            title: "Research Intern",
            org: "Experiential Learning Centre · Thapar Institute",
            date: "May – Aug 2025",
            desc: "Developed a three-model ensemble to detect ransomware-related activity from Windows event logs and built encrypted off-host archival using IPFS and blockchain-anchored integrity proofs.",
            links: &[],
        },
    ];

    view! {
        <section id="experience" aria-labelledby="experience-title" class="max-w-4xl mx-auto px-6 py-24">
            <div class="flex items-center gap-4 mb-16">
                <div class="h-px bg-zinc-800 flex-1"></div>
                <h2 id="experience-title" class="text-xl sm:text-2xl font-bold text-orange-500 uppercase tracking-widest">"// Execution_Log"</h2>
                <div class="h-px bg-zinc-800 flex-1"></div>
            </div>

            <div class="relative border-l border-zinc-800 ml-3 md:ml-6 space-y-12">
                {history.into_iter().map(|role| view! {
                    <div class="relative pl-8 md:pl-12 group">
                        <div aria-hidden="true" class="absolute -left-[5px] top-2 w-2.5 h-2.5 rounded-full bg-zinc-800 border border-zinc-950 group-hover:bg-orange-500 group-hover:shadow-[0_0_10px_rgba(249,115,22,0.6)] transition-all duration-300"></div>

                        <div class="flex flex-col items-start sm:flex-row sm:justify-between sm:items-baseline mb-2">
                            <h3 class="text-xl font-bold text-white group-hover:text-orange-400 transition-colors">
                                {role.title}
                            </h3>
                            <span class="font-mono text-xs text-zinc-400 border border-zinc-800 px-2 py-1 rounded mt-2 sm:mt-0">
                                {role.date}
                            </span>
                        </div>

                        <div class="text-sm font-mono text-orange-500/80 mb-3">
                            {role.org}
                        </div>

                        <p class="text-zinc-400 leading-relaxed text-sm max-w-2xl">
                            {role.desc}
                        </p>
                        {(!role.links.is_empty()).then(|| view! {
                            <ul class="mt-3 flex flex-wrap gap-x-4 gap-y-2">
                                {role.links.iter().map(|&(label, url)| view! {
                                    <li>
                                        <a href=url target="_blank" rel="noopener noreferrer" class="text-xs text-orange-300 underline underline-offset-4 hover:text-white">
                                            {label}<span aria-hidden="true">" ↗"</span>
                                        </a>
                                    </li>
                                }).collect_view()}
                            </ul>
                        })}
                    </div>
                }).collect_view()}
            </div>
        </section>
    }
}
