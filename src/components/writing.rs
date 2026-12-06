use leptos::prelude::*;

pub const SUMMER_OF_BITCOIN_ARTICLE: &str =
    "https://blog.summerofbitcoin.org/from-a-500-hackathon-to-bitcoin-open-source/";

#[component]
pub fn Writing() -> impl IntoView {
    let notes = [
        (
            "Project documentation · Awaaz",
            "Designing a conversational PSBT review",
            "How the prototype explains transaction facts and keeps payment approval in the wallet.",
            "https://github.com/EliteCoder18/Awaaz/blob/main/docs/conversational-review.md",
        ),
        (
            "Project documentation · TrustFutures",
            "Where the testnet prototype stops",
            "The controls the project tests, what the cross-chain proof demonstrates, and what production would require.",
            "https://github.com/EliteCoder18/trustfutures/blob/master/docs/production-readiness.md",
        ),
    ];

    view! {
        <section id="writing" data-story-chapter="4" aria-labelledby="writing-title" class="section-shell content-section">
            <header class="section-heading">
                <div>
                    <p class="eyebrow">"Articles and project notes"</p>
                    <h2 id="writing-title" class="section-title">"Writing"</h2>
                </div>
            </header>

            <div class="writing-grid">
                <article class="featured-article">
                    <p class="eyebrow">"Summer of Bitcoin Blog · "<time datetime="2026-08-21">"21 Aug 2026"</time></p>
                    <h3>"From a $500 Hackathon to Bitcoin Open Source: My Summer with BDK"</h3>
                    <p>"A first-person account of going from learning Bitcoin and Rust to contributing to wallet persistence, dependency testing, and the Esplora client."</p>
                    <a href=SUMMER_OF_BITCOIN_ARTICLE class="inline-link">"Read the article"<span aria-hidden="true">"↗"</span></a>
                </article>
                <div class="writing-notes">
                    {notes.into_iter().map(|(source, title, description, href)| view! {
                        <article>
                            <p class="eyebrow">{source}</p>
                            <h3><a href=href>{title}<span aria-hidden="true">" ↗"</span></a></h3>
                            <p>{description}</p>
                        </article>
                    }).collect_view()}
                </div>
            </div>
        </section>
    }
}
