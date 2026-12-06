use crate::components::project_card::ProjectCard;
use crate::models::Project;
use leptos::prelude::*;

#[component]
pub fn Projects() -> impl IntoView {
    let projects = vec![
        Project {
            id: 1,
            title: "Awaaz".into(),
            description: "A Hindi and English testnet Bitcoin payment-review prototype. It compares a confirmed payment intent against an unsigned PSBT and explains discrepancies locally before signing.".into(),
            tech_stack: vec!["TypeScript".into(), "React".into(), "bitcoinjs-lib".into(), "PSBT".into()],
            link: "https://github.com/EliteCoder18/Awaaz".into(),
        },
        Project {
            id: 2,
            title: "Ecash Prime".into(),
            description: "Co-developed an ecash wallet prototype for Foundation Passport Prime, using animated QR codes to pass requests to the hardware device for on-device approval. First prize, Most Useful App.".into(),
            tech_stack: vec!["Rust".into(), "Cashu".into(), "Fedimint".into(), "SwiftUI".into(), "Slint".into()],
            link: "https://github.com/MrImmortal09/prime-fedimint-signer".into(),
        },
        Project {
            id: 3,
            title: "TrustFutures".into(),
            description: "A testnet market for performance bonds on ERC-8004 agent tasks. Proofs connect Sepolia task outcomes to policy settlement on Creditcoin.".into(),
            tech_stack: vec!["TypeScript".into(), "Solidity".into(), "Next.js".into(), "Creditcoin".into()],
            link: "https://github.com/EliteCoder18/trustfutures".into(),
        },
        Project {
            id: 4,
            title: "Mempool Galaxy".into(),
            description: "A terminal visualization that turns incoming Bitcoin mempool transactions into moving particles. A Rust workspace separates the WebSocket feed, simulation and renderer.".into(),
            tech_stack: vec!["Rust".into(), "Tokio".into(), "Crossterm".into(), "WebSockets".into()],
            link: "https://github.com/EliteCoder18/mempool-galaxy".into(),
        },
        Project {
            id: 5,
            title: "Sherlock".into(),
            description: "A Rust Bitcoin analytics engine with nine transaction heuristics, including CoinJoin, change detection and common-input ownership, with confidence scores and documented limits.".into(),
            tech_stack: vec!["Rust".into(), "Bitcoin".into(), "Chain analysis".into()],
            link: "https://github.com/EliteCoder18/Sherlock".into(),
        },
        Project {
            id: 6,
            title: "Coin-Smith".into(),
            description: "A Bitcoin transaction builder with UTXO selection, virtual-byte fee estimates and PSBT generation across four script types. Fixtures cover RBF and locktime. First prize, Bitcoin Developer Challenge.".into(),
            tech_stack: vec!["Rust".into(), "Bitcoin".into(), "PSBT".into()],
            link: "https://github.com/EliteCoder18/Coin-Smith".into(),
        },
        Project {
            id: 7,
            title: "Chain-Lens".into(),
            description: "A Rust toolkit with CLI and web interfaces for parsing, validating and inspecting raw Bitcoin blocks and transactions.".into(),
            tech_stack: vec!["Rust".into(), "Bitcoin".into(), "CLI".into()],
            link: "https://github.com/EliteCoder18/Chain-Lens".into(),
        },
        Project {
            id: 8,
            title: "LearnXTrade".into(),
            description: "A peer-learning platform for exchanging skills through structured lessons, practical challenges and collaboration.".into(),
            tech_stack: vec!["JavaScript".into(), "CSS".into(), "Python".into()],
            link: "https://github.com/EliteCoder18/LearnXtrade".into(),
        },
        Project {
            id: 9,
            title: "Encrypted Log Storage".into(),
            description: "A pipeline that encrypts system logs, backs them up to IPFS and anchors content hashes on-chain for tamper-evident, off-host archival.".into(),
            tech_stack: vec!["Python".into(), "IPFS".into(), "Blockchain".into()],
            link: "https://github.com/EliteCoder18/EncryptedLogStorage".into(),
        },
        Project {
            id: 10,
            title: "ProofNest".into(),
            description: "A blockchain-based platform for registering digital content and verifying its authenticity. First prize, Surreal BlockseBlock.".into(),
            tech_stack: vec!["JavaScript".into(), "Rust".into()],
            link: "https://github.com/EliteCoder18/Proofnest".into(),
        },
        Project {
            id: 11,
            title: "Hostel Hustle".into(),
            description: "A campus marketplace for students to list, find, sell and exchange items across hostels.".into(),
            tech_stack: vec!["JavaScript".into(), "Go".into(), "MySQL".into()],
            link: "https://github.com/EliteCoder18/Hostel-Hustle".into(),
        },
        Project {
            id: 12,
            title: "Journey to Rustacean".into(),
            description: "A hands-on Rust learning journal with exercises, experiments and small projects.".into(),
            tech_stack: vec!["Rust".into()],
            link: "https://github.com/EliteCoder18/journey-to-rustacean".into(),
        },
    ];

    view! {
        <section id="projects" class="max-w-6xl mx-auto px-6 py-24">
            <div class="flex items-center gap-4 mb-12">
                <div class="h-px bg-zinc-800 flex-1"></div>
                <h2 class="text-2xl font-bold text-orange-500 uppercase tracking-widest">"// Mined_Blocks"</h2>
                <div class="h-px bg-zinc-800 flex-1"></div>
            </div>

            <div class="grid grid-cols-1 md:grid-cols-2 gap-8">
                <For
                    each=move || projects.clone()
                    key=|p| p.id
                    children=|p| view! { <ProjectCard project=p /> }
                />
            </div>
        </section>
    }
}
