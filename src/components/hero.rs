use leptos::prelude::*;

#[component]
pub fn Hero() -> impl IntoView {
    view! {
        <section id="home" tabindex="-1" aria-labelledby="home-title" class="section-shell hero">
            <div class="hero-copy">
                <p class="eyebrow hero-status"><span aria-hidden="true"></span>"Bitcoin open-source developer"</p>
                <h1 id="home-title">"Rishit"<br /><span>"Modi."</span></h1>
                <p class="hero-intro">"I build Bitcoin infrastructure in Rust."</p>
                <p class="hero-bio">
                    "Bitshala Fellow and Summer of Bitcoin ’26 alumnus, contributing to Bitcoin Dev Kit."
                </p>
                <div class="hero-actions">
                    <a href="#projects" class="button button-primary">"Explore my work"<span aria-hidden="true">"↘"</span></a>
                    <a href="#experience" class="button button-outline">"Execution log"</a>
                </div>
            </div>
            <figure class="hero-figure">
                <div class="hero-visual">
                    <img src="/open-source-block.webp" width="900" height="900" alt="" fetchpriority="high" />
                </div>
                <figcaption>
                    <span>"Current focus"</span>
                    <a href="#experience">"Bitcoin Dev Kit "<span aria-hidden="true">"↗"</span></a>
                </figcaption>
            </figure>
        </section>
    }
}
