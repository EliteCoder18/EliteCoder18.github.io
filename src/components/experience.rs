use leptos::prelude::*;

const SUMMER_OF_BITCOIN_ARTICLE: &str =
    "https://blog.summerofbitcoin.org/from-a-500-hackathon-to-bitcoin-open-source/";

struct LogEntry {
    date: &'static str,
    title: &'static str,
    context: &'static str,
    description: &'static str,
    links: &'static [(&'static str, &'static str)],
}

const LOG: &[LogEntry] = &[
    LogEntry {
        date: "03 Dec 2026",
        title: "Backported the no_std Serde fix",
        context: "Bitcoin Dev Kit · Merged",
        description: "Backported the Serde feature fix to BDK’s 0.23.x branch, preserving no_std support for the chain and core crates.",
        links: &[(
            "BDK #2466",
            "https://github.com/bitcoindevkit/bdk/pull/2466",
        )],
    },
    LogEntry {
        date: "Nov 2026",
        title: "Wallet dependency and MSRV testing",
        context: "bdk_wallet · Open proposal",
        description: "Revised the open proposal to replace manual dependency pinning with cargo-rbmt and checked-in lockfiles so CI can exercise recent and minimum dependency versions.",
        links: &[(
            "bdk_wallet #494",
            "https://github.com/bitcoindevkit/bdk_wallet/pull/494",
        )],
    },
    LogEntry {
        date: "2026",
        title: "Ecash Prime won Most Useful App",
        context: "First prize · Bitmela",
        description: "Co-developed an ecash wallet prototype with animated QR communication and on-device payment review on Foundation Passport Prime.",
        links: &[(
            "Team repository",
            "https://github.com/MrImmortal09/prime-fedimint-signer",
        )],
    },
    LogEntry {
        date: "Sep 2026 – Present",
        title: "Developer Fellow",
        context: "Bitshala Fellowship · Bitcoin Dev Kit",
        description: "Selected for a funded open-source fellowship. Investigate Rust dependency compatibility, API stability, and no_std and WebAssembly builds. Coordinate fixes and backports across BDK crates.",
        links: &[(
            "BDK fellowship work · Backport #2466",
            "https://github.com/bitcoindevkit/bdk/pull/2466",
        )],
    },
    LogEntry {
        date: "05 Sep 2026",
        title: "Opt-in structured HTTP logging",
        context: "rust-esplora-client · Open proposal",
        description: "Proposed structured logs for HTTP requests and retries, with tests for retry behavior and for keeping headers and message bodies out of logs.",
        links: &[(
            "Logging proposal #253",
            "https://github.com/bitcoindevkit/rust-esplora-client/pull/253",
        )],
    },
    LogEntry {
        date: "21 Aug 2026",
        title: "Published My Summer with BDK",
        context: "Summer of Bitcoin Blog",
        description: "Wrote about learning through Bitshala, getting started in Bitcoin open source, and the wallet and Esplora work that followed.",
        links: &[("Read the article", SUMMER_OF_BITCOIN_ARTICLE)],
    },
    LogEntry {
        date: "20 Aug 2026",
        title: "Async Esplora request pipelining",
        context: "rust-esplora-client · Merged",
        description: "Enabled pipelining for asynchronous GET requests in the Esplora client.",
        links: &[(
            "Pipelining #245",
            "https://github.com/bitcoindevkit/rust-esplora-client/pull/245",
        )],
    },
    LogEntry {
        date: "10 Aug 2026",
        title: "Separate mempool.space client",
        context: "rust-esplora-client · Open proposal",
        description: "Proposed a dedicated Rust client for mempool.space and shared response types in the Esplora workspace.",
        links: &[(
            "Mempool client proposal #238",
            "https://github.com/bitcoindevkit/rust-esplora-client/pull/238",
        )],
    },
    LogEntry {
        date: "Jul – Aug 2026",
        title: "Signed-commit checks and stale-issue triage",
        context: "bdk_wallet · Merged",
        description: "Added a signed-commit check to the integration workflow and automated stale-issue triage.",
        links: &[
            (
                "Signed-commit check #496",
                "https://github.com/bitcoindevkit/bdk_wallet/pull/496",
            ),
            (
                "Stale-issue triage #497",
                "https://github.com/bitcoindevkit/bdk_wallet/pull/497",
            ),
        ],
    },
    LogEntry {
        date: "May – Aug 2026",
        title: "Developer Mentee",
        context: "Summer of Bitcoin · Bitcoin Dev Kit",
        description: "Worked with mentor Steve Myers on wallet database compatibility across releases, dependency and MSRV testing with cargo-rbmt, HTTP client changes, and repository automation.",
        links: &[("My Summer with BDK", SUMMER_OF_BITCOIN_ARTICLE)],
    },
    LogEntry {
        date: "14 Jun 2026",
        title: "Fixed Serde features for no_std builds",
        context: "rust-miniscript · Merged",
        description: "Traced a cross-crate no_std build failure to Serde feature configuration and fixed it upstream in rust-miniscript.",
        links: &[(
            "rust-miniscript fix #987",
            "https://github.com/rust-bitcoin/rust-miniscript/pull/987",
        )],
    },
    LogEntry {
        date: "2026",
        title: "Coin-Smith won the Bitcoin Developer Challenge",
        context: "First prize",
        description: "Built a Rust transaction builder with UTXO selection, virtual-byte fee calculation, PSBTs, and test fixtures for RBF and locktime.",
        links: &[(
            "Project repository",
            "https://github.com/EliteCoder18/Coin-Smith",
        )],
    },
    LogEntry {
        date: "2026",
        title: "Marketing Head",
        context: "Saturnalia · Thapar Institute",
        description: "Led corporate partnerships for the festival and secured ₹4 lakh in cash sponsorship and a ₹17 lakh in-kind partnership.",
        links: &[],
    },
    LogEntry {
        date: "14 Feb 2026",
        title: "Fixed coin-selection metric ordering",
        context: "coin-select · Merged",
        description: "Preserved the intended ordering when branch-and-bound coin selection combines multiple scoring metrics.",
        links: &[(
            "coin-select #39",
            "https://github.com/bitcoindevkit/coin-select/pull/39",
        )],
    },
    LogEntry {
        date: "Oct 2025",
        title: "Oracle Cloud Infrastructure AI Foundations Associate",
        context: "Oracle · Certification",
        description: "Earned the OCI 2025 AI Foundations Associate certification, valid through October 2027.",
        links: &[],
    },
    LogEntry {
        date: "2025",
        title: "Frosh Coordinator",
        context: "Thapar Institute",
        description: "Coordinated 26+ orientation events for 4,000+ incoming students.",
        links: &[],
    },
    LogEntry {
        date: "May – Aug 2025",
        title: "Research Intern",
        context: "Experiential Learning Centre · Thapar Institute",
        description: "Built a three-model ensemble that analyzed Windows event logs and triggered containment. Archived encrypted logs off-host on IPFS and explored Substrate and Ethereum for independent integrity proofs.",
        links: &[(
            "Encrypted Log Storage",
            "https://github.com/EliteCoder18/EncryptedLogStorage",
        )],
    },
    LogEntry {
        date: "2025",
        title: "ProofNest won Surreal BlockseBlock",
        context: "First prize · $500",
        description: "Built a platform for registering digital content and verifying its authenticity on-chain.",
        links: &[(
            "ProofNest repository",
            "https://github.com/EliteCoder18/Proofnest",
        )],
    },
    LogEntry {
        date: "2024 – 2028",
        title: "B.Tech, Electronics & Computer Engineering",
        context: "Thapar Institute · Expected 2028",
        description: "Studying electronics and computer engineering in Patiala, India.",
        links: &[],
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
                {LOG.iter().map(|entry| view! {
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

                        <p class="text-zinc-400 leading-relaxed text-sm max-w-2xl">
                            {entry.description}
                        </p>
                        {(!entry.links.is_empty()).then(|| view! {
                            <ul class="mt-3 flex flex-wrap gap-x-4 gap-y-2">
                                {entry.links.iter().map(|&(label, href)| view! {
                                    <li>
                                        <a href=href class="text-xs text-orange-400 underline underline-offset-4 hover:text-white">
                                            {label}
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
