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
        date: "02 Dec 2026",
        kind: LogKind::OpenSource,
        title: "Backported the no_std Serde fix",
        context: "Bitcoin Dev Kit · Merged",
        description: "Backported the feature configuration to BDK’s 0.23.x branch so Serde does not implicitly enable the standard library in no_std builds.",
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
        description: "Work on Rust dependency compatibility, no_std builds, and HTTP client observability. Proposed opt-in structured Esplora logging with tests for retries and sensitive-data omission.",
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
        date: "Aug 2026",
        kind: LogKind::OpenSource,
        title: "Async Esplora request pipelining",
        context: "rust-esplora-client · Merged",
        description: "Enabled pipelining for asynchronous GET requests. Also proposed a dedicated mempool.space client and shared types.",
        links: &[
            (
                "Pipelining #245",
                "https://github.com/bitcoindevkit/rust-esplora-client/pull/245",
            ),
            (
                "Mempool client proposal #238",
                "https://github.com/bitcoindevkit/rust-esplora-client/pull/238",
            ),
        ],
    },
    LogEntry {
        date: "May – Aug 2026",
        kind: LogKind::Experience,
        title: "Developer Mentee",
        context: "Summer of Bitcoin · Bitcoin Dev Kit",
        description: "Worked with mentor Steve Myers on wallet persistence across releases, dependency testing, and repository automation.",
        links: &[
            (
                "rust-miniscript fix #987",
                "https://github.com/rust-bitcoin/rust-miniscript/pull/987",
            ),
            (
                "Signed-commit CI #496",
                "https://github.com/bitcoindevkit/bdk_wallet/pull/496",
            ),
        ],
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
        description: "Built a three-model ensemble to detect signs of ransomware activity in Windows event logs and an encrypted off-host archive using IPFS and on-chain integrity proofs.",
        links: &[(
            "Encrypted Log Storage",
            "https://github.com/EliteCoder18/EncryptedLogStorage",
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
                <p class="section-copy">"Upstream contributions, research, and milestones along the way."</p>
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
                <p class="result-count" role="status">{move || format!("{} of {} entries", visible().count(), LOG.len())}</p>
            </div>
            <ol id="execution-entries" class="execution-entries">
                <For each=visible key=|entry| entry.title children=|entry| view! { <ExecutionEntry entry /> } />
            </ol>
            <Show when=move || selected.get().is_none()>
                <button type="button" class="button button-outline log-more"
                    aria-controls="execution-entries"
                    aria-expanded=move || if expanded.get() { "true" } else { "false" }
                    on:click=move |_| set_expanded.update(|expanded| *expanded = !*expanded)>
                    {move || if expanded.get() { "Show recent entries" } else { "Show earlier entries" }}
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
