use crate::components::project_card::ProjectCard;
use crate::models::{Category, Project, ProjectIllustration};
use leptos::prelude::*;

const PROJECTS: &[Project] = &[
    Project {
        title: "Awaaz",
        description: "A Hindi and English Bitcoin payment-review prototype. It compares a confirmed payment intent against an unsigned PSBT and explains discrepancies locally before signing.",
        category: Category::Bitcoin,
        tech_stack: &["TypeScript", "React", "bitcoinjs-lib", "PSBT"],
        note: Some("Testnet prototype"),
        illustration: Some(ProjectIllustration::PaymentReview),
        repository: Some("https://github.com/EliteCoder18/Awaaz"),
    },
    Project {
        title: "Ecash Prime",
        description: "Co-developed an ecash wallet prototype for Foundation Passport Prime, using animated QR codes to pass requests to the hardware device for on-device approval.",
        category: Category::Bitcoin,
        tech_stack: &["Rust", "Cashu", "Fedimint", "SwiftUI", "Slint"],
        note: Some("1st prize · Most Useful App"),
        illustration: Some(ProjectIllustration::HardwareApproval),
        repository: Some("https://github.com/MrImmortal09/prime-fedimint-signer"),
    },
    Project {
        title: "TrustFutures",
        description: "A testnet market for performance bonds on ERC-8004 agent tasks. Proofs connect Sepolia task outcomes to policy settlement on Creditcoin.",
        category: Category::Apps,
        tech_stack: &["TypeScript", "Solidity", "Next.js", "Creditcoin"],
        note: Some("Testnet prototype"),
        illustration: None,
        repository: Some("https://github.com/EliteCoder18/trustfutures"),
    },
    Project {
        title: "Mempool Galaxy",
        description: "A terminal visualization that turns incoming Bitcoin mempool transactions into moving particles. A Rust workspace separates the WebSocket feed, simulation and renderer.",
        category: Category::Bitcoin,
        tech_stack: &["Rust", "Tokio", "Crossterm", "WebSockets"],
        note: None,
        illustration: None,
        repository: Some("https://github.com/EliteCoder18/mempool-galaxy"),
    },
    Project {
        title: "Sherlock",
        description: "A Rust Bitcoin analytics engine with nine transaction heuristics, including CoinJoin, change detection and common-input ownership, with confidence scores and documented limits.",
        category: Category::Bitcoin,
        tech_stack: &["Rust", "Bitcoin", "Chain analysis"],
        note: None,
        illustration: None,
        repository: Some("https://github.com/EliteCoder18/Sherlock"),
    },
    Project {
        title: "Coin-Smith",
        description: "A Bitcoin transaction builder with UTXO selection, virtual-byte fee estimates and PSBT generation across four script types. Fixtures cover RBF and locktime.",
        category: Category::Bitcoin,
        tech_stack: &["Rust", "Bitcoin", "PSBT"],
        note: Some("1st prize · Bitcoin Developer Challenge"),
        illustration: None,
        repository: Some("https://github.com/EliteCoder18/Coin-Smith"),
    },
    Project {
        title: "Chain-Lens",
        description: "A Rust toolkit with CLI and web interfaces for parsing, validating and inspecting raw Bitcoin blocks and transactions.",
        category: Category::Bitcoin,
        tech_stack: &["Rust", "Bitcoin", "CLI"],
        note: None,
        illustration: None,
        repository: Some("https://github.com/EliteCoder18/Chain-Lens"),
    },
    Project {
        title: "LearnXTrade",
        description: "A peer-learning platform for exchanging skills through structured lessons, practical challenges and collaboration.",
        category: Category::Apps,
        tech_stack: &["JavaScript", "CSS", "Python"],
        note: None,
        illustration: None,
        repository: Some("https://github.com/EliteCoder18/LearnXtrade"),
    },
    Project {
        title: "Encrypted Log Storage",
        description: "A pipeline that encrypts system logs, backs them up to IPFS and anchors content hashes on-chain for tamper-evident, off-host archival.",
        category: Category::Security,
        tech_stack: &["Python", "IPFS", "Blockchain"],
        note: None,
        illustration: None,
        repository: Some("https://github.com/EliteCoder18/EncryptedLogStorage"),
    },
    Project {
        title: "ProofNest",
        description: "A blockchain-based platform for registering digital content and verifying its authenticity.",
        category: Category::Apps,
        tech_stack: &["JavaScript", "Rust"],
        note: Some("1st prize · Surreal BlockseBlock"),
        illustration: None,
        repository: Some("https://github.com/EliteCoder18/Proofnest"),
    },
    Project {
        title: "Hostel Hustle",
        description: "A campus marketplace for students to list, find, sell and exchange items across hostels.",
        category: Category::Apps,
        tech_stack: &["JavaScript", "Go", "MySQL"],
        note: None,
        illustration: None,
        repository: Some("https://github.com/EliteCoder18/Hostel-Hustle"),
    },
    Project {
        title: "Journey to Rustacean",
        description: "A hands-on Rust learning journal with exercises, experiments and small projects.",
        category: Category::Learning,
        tech_stack: &["Rust"],
        note: None,
        illustration: None,
        repository: Some("https://github.com/EliteCoder18/journey-to-rustacean"),
    },
];

#[component]
pub fn Projects() -> impl IntoView {
    let (selected, set_selected) = signal(None::<Category>);
    let visible_projects = move || {
        let category = selected.get();
        PROJECTS
            .iter()
            .copied()
            .filter(move |project| category.is_none_or(|category| category == project.category))
    };

    view! {
        <section id="projects" data-story-chapter="2" aria-labelledby="projects-title" class="section-shell content-section">
            <header class="section-heading">
                <div>
                    <p class="eyebrow">"Portfolio"</p>
                    <h2 id="projects-title" class="section-title">"Selected work"</h2>
                </div>
                <p class="section-copy">"Wallet prototypes, Bitcoin tooling, and experiments in privacy and verification."</p>
            </header>

            <div class="section-controls">
                <div class="filter-bar" role="group" aria-label="Filter projects">
                    {std::iter::once(None).chain(Category::ALL.map(Some)).map(|filter| {
                        view! {
                            <button
                                type="button"
                                class="filter-button"
                                aria-controls="project-grid"
                                aria-pressed=move || if selected.get() == filter { "true" } else { "false" }
                                on:click=move |_| set_selected.set(filter)
                            >
                                {filter.map_or("All", Category::label)}
                            </button>
                        }
                    }).collect_view()}
                </div>

                <p class="result-count" role="status">
                    {move || format!("Showing {} of {} projects", visible_projects().count(), PROJECTS.len())}
                </p>
            </div>

            <div id="project-grid" class="project-grid">
                <For
                    each=visible_projects
                    key=|project| project.title
                    children=|project| view! { <ProjectCard project /> }
                />
            </div>
        </section>
    }
}
