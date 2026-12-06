use leptos::prelude::*;

#[component]
pub fn StoryStage() -> impl IntoView {
    view! {
        <figure class="story-stage" data-story-stage>
            <div class="stage-frame">
                <div class="stage-heading">
                    <span class="stage-title"><span aria-hidden="true"></span>"The Bitcoin build"</span>
                    <button type="button" class="stage-control" data-story-toggle hidden>
                        "Pause animation"
                    </button>
                </div>
                <div class="stage-media" data-story-media>
                    <img class="stage-poster" src="/open-source-block.webp" width="900" height="900"
                        alt="" fetchpriority="high" />
                    <canvas data-story-canvas aria-hidden="true"></canvas>
                </div>
                <div class="stage-status" data-story-status hidden aria-hidden="true">
                    <span data-story-caption>"Sealed block"</span>
                    <span class="stage-progress"><span data-story-meter></span></span>
                    <span data-story-counter>"01 / 07"</span>
                </div>
            </div>
            <figcaption class="sr-only">
                "As you scroll, a graphite block opens, circuits charge a Bitcoin, and the coin drops onto a floor."
            </figcaption>
        </figure>
    }
}

#[component]
pub fn Journey() -> impl IntoView {
    let moments = [
        (
            "2025",
            "A first hackathon, then Rust",
            "A first-place finish with ProofNest got me curious about how decentralized systems actually work. I started learning Rust and joined Bitshala cohorts on Mastering Bitcoin and using Bitcoin from the command line.",
        ),
        (
            "2026",
            "Learning by building",
            "After Saving Satoshi, I built tools for inspecting blocks, constructing transactions, and exploring how wallets behave. Those projects led me to Summer of Bitcoin and my first upstream work with Bitcoin Dev Kit.",
        ),
        (
            "Now",
            "Making wallet infrastructure more reliable",
            "As a Bitshala Fellow, I work on Rust compatibility, dependency testing, and the HTTP clients that wallets rely on.",
        ),
    ];

    view! {
        <section id="journey" class="section-shell content-section" data-story-chapter="1" aria-labelledby="journey-title">
            <header class="section-heading">
                <div>
                    <p class="eyebrow">"My journey"</p>
                    <h2 id="journey-title" class="section-title">"Opening the block"</h2>
                </div>
            </header>
            <ol class="journey-moments">
                {moments.into_iter().map(|(date, title, description)| view! {
                    <li>
                        <p class="entry-date">{date}</p>
                        <div>
                            <h3>{title}</h3>
                            <p>{description}</p>
                        </div>
                    </li>
                }).collect_view()}
            </ol>
        </section>
    }
}

#[component]
pub fn Landing() -> impl IntoView {
    view! {
        <section id="landing" class="section-shell content-section landing-section"
            data-story-chapter="6" aria-labelledby="landing-title">
            <div>
                <h2 id="landing-title" class="section-title">"The work goes on."</h2>
                <p class="section-copy">
                    "I’m still building, testing, and contributing upstream. Follow the next change on GitHub."
                </p>
                <div class="hero-actions">
                    <a href="https://github.com/EliteCoder18" class="button button-primary">"Follow on GitHub"<span aria-hidden="true">"↗"</span></a>
                    <a href="#home" class="button button-outline">"Back to the beginning"<span aria-hidden="true">"↑"</span></a>
                </div>
            </div>
        </section>
    }
}
