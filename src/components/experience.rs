use leptos::prelude::*;

use crate::components::writing::SUMMER_OF_BITCOIN_ARTICLE;

#[derive(Clone, Copy, PartialEq, Eq)]
enum LogKind {
    OpenSource,
    Experience,
    Milestone,
    Writing,
}

impl LogKind {
    const ALL: [Self; 4] = [
        Self::OpenSource,
        Self::Experience,
        Self::Milestone,
        Self::Writing,
    ];

    fn filter_label(self) -> &'static str {
        match self {
            Self::OpenSource => "Open source",
            Self::Experience => "Experience",
            Self::Milestone => "Milestones",
            Self::Writing => "Writing",
        }
    }
}

struct LogEntry {
    date: &'static str,
    kind: LogKind,
    title: &'static str,
    context: &'static str,
    description: &'static str,
    links: &'static [(&'static str, &'static str)],
}

const LOG: &[LogEntry] = &[
    LogEntry {
        date: "03 Dec 2026",
        kind: LogKind::OpenSource,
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
        kind: LogKind::OpenSource,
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
        kind: LogKind::Milestone,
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
        kind: LogKind::Experience,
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
        kind: LogKind::OpenSource,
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
        kind: LogKind::Writing,
        title: "Published My Summer with BDK",
        context: "Summer of Bitcoin Blog",
        description: "Wrote about learning through Bitshala, getting started in Bitcoin open source, and the wallet and Esplora work that followed.",
        links: &[("Read the article", SUMMER_OF_BITCOIN_ARTICLE)],
    },
    LogEntry {
        date: "20 Aug 2026",
        kind: LogKind::OpenSource,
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
        kind: LogKind::OpenSource,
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
        kind: LogKind::OpenSource,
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
        kind: LogKind::Experience,
        title: "Developer Mentee",
        context: "Summer of Bitcoin · Bitcoin Dev Kit",
        description: "Worked with mentor Steve Myers on wallet database compatibility across releases, dependency and MSRV testing with cargo-rbmt, HTTP client changes, and repository automation.",
        links: &[("My Summer with BDK", SUMMER_OF_BITCOIN_ARTICLE)],
    },
    LogEntry {
        date: "14 Jun 2026",
        kind: LogKind::OpenSource,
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
        kind: LogKind::Milestone,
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
        kind: LogKind::Experience,
        title: "Marketing Head",
        context: "Saturnalia · Thapar Institute",
        description: "Led corporate partnerships for the festival and secured ₹4 lakh in cash sponsorship and a ₹17 lakh in-kind partnership.",
        links: &[],
    },
    LogEntry {
        date: "14 Feb 2026",
        kind: LogKind::OpenSource,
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
        kind: LogKind::Milestone,
        title: "Oracle Cloud Infrastructure AI Foundations Associate",
        context: "Oracle · Certification",
        description: "Earned the OCI 2025 AI Foundations Associate certification, valid through October 2027.",
        links: &[],
    },
    LogEntry {
        date: "2025",
        kind: LogKind::Experience,
        title: "Frosh Coordinator",
        context: "Thapar Institute",
        description: "Coordinated 26+ orientation events for 4,000+ incoming students.",
        links: &[],
    },
    LogEntry {
        date: "May – Aug 2025",
        kind: LogKind::Experience,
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
        kind: LogKind::Milestone,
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
        kind: LogKind::Experience,
        title: "B.Tech, Electronics & Computer Engineering",
        context: "Thapar Institute · Expected 2028",
        description: "Studying electronics and computer engineering in Patiala, India.",
        links: &[],
    },
];

const PREVIEW_COUNT: usize = 6;

#[component]
pub fn Experience() -> impl IntoView {
    let (selected, set_selected) = signal(None::<LogKind>);
    let (expanded, set_expanded) = signal(false);
    let visible = move || {
        let kind = selected.get();
        let limit = if kind.is_some() || expanded.get() {
            LOG.len()
        } else {
            PREVIEW_COUNT
        };
        LOG.iter()
            .filter(move |entry| kind.is_none_or(|kind| kind == entry.kind))
            .take(limit)
    };

    view! {
        <section id="experience" data-story-chapter="3" aria-labelledby="experience-title" class="section-shell content-section">
            <header class="section-heading">
                <div>
                    <p class="eyebrow">"Activity"</p>
                    <h2 id="experience-title" class="section-title">"Execution log"</h2>
                </div>
                <p class="section-copy">"Open-source contributions, fellowships, research, and milestones."</p>
            </header>
            <div class="section-controls">
                <div class="filter-bar" role="group" aria-label="Filter execution log">
                    {std::iter::once(None).chain(LogKind::ALL.map(Some)).map(|filter| view! {
                        <button type="button" class="filter-button" aria-controls="execution-entries"
                            aria-pressed=move || if selected.get() == filter { "true" } else { "false" }
                            on:click=move |_| set_selected.set(filter)>
                            {filter.map_or("All activity", LogKind::filter_label)}
                        </button>
                    }).collect_view()}
                </div>
                <p class="result-count" role="status">{move || {
                    let count = visible().count();
                    if selected.get().is_none() && count < LOG.len() {
                        format!("Showing {count} of {} entries", LOG.len())
                    } else if count == 1 {
                        "1 entry".into()
                    } else {
                        format!("{count} entries")
                    }
                }}</p>
            </div>
            <ol id="execution-entries" class="execution-entries">
                <For each=visible key=|entry| entry.title children=|entry| view! { <ExecutionEntry entry /> } />
            </ol>
            <Show when=move || selected.get().is_none()>
                <button type="button" class="button button-outline log-more"
                    aria-controls="execution-entries"
                    aria-expanded=move || if expanded.get() { "true" } else { "false" }
                    on:click=move |_| set_expanded.update(|expanded| *expanded = !*expanded)>
                    {move || if expanded.get() { "Show recent entries" } else { "Show all entries" }}
                </button>
            </Show>
        </section>
    }
}

#[component]
fn ExecutionEntry(entry: &'static LogEntry) -> impl IntoView {
    view! {
        <li class="execution-entry">
            <p class="entry-date">{entry.date}</p>
            <div class="entry-content">
                <p class="entry-context">{entry.context}</p>
                <h3>{entry.title}</h3>
                <p>{entry.description}</p>
                {(!entry.links.is_empty()).then(|| view! {
                    <ul class="entry-links" aria-label="Related links">
                        {entry.links.iter().map(|&(label, href)| view! {
                            <li><a href=href class="inline-link">{label}<span aria-hidden="true">"↗"</span></a></li>
                        }).collect_view()}
                    </ul>
                })}
            </div>
        </li>
    }
}
