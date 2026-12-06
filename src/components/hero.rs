use leptos::prelude::*;

#[component]
pub fn Hero() -> impl IntoView {
    view! {
        <section id="home" tabindex="-1" aria-labelledby="home-title" class="section-shell hero" data-story-chapter="0">
            <div class="hero-copy">
                <p class="eyebrow hero-status"><span aria-hidden="true"></span>"Bitcoin open-source developer"</p>
                <h1 id="home-title">"Rishit"<br /><span>"Modi."</span></h1>
                <p class="hero-intro">"I build Bitcoin infrastructure in Rust."</p>
                <p class="hero-bio">
                    "Bitshala Fellow and Summer of Bitcoin ’26 alumnus, contributing to Bitcoin Dev Kit."
                </p>
                <div class="hero-actions">
                    <a href="#journey" class="button button-primary">"Start the journey"<span aria-hidden="true">"↘"</span></a>
                    <a href="#projects" class="button button-outline">"Explore my work"</a>
                </div>
            </div>
        </section>
    }
}
