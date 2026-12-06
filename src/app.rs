use leptos::prelude::*;

use crate::components::block_pit::BlockPit;
use crate::components::contact_form::Contact;
use crate::components::experience::Experience;
use crate::components::footer::Footer;
use crate::components::mining_hero::MiningHero;
use crate::components::navbar::Navbar;
use crate::components::projects::Projects;

#[component]
pub fn App() -> impl IntoView {
    view! {
        <div class="bg-mine-depths min-h-screen text-zinc-200 font-mono selection:bg-orange-500 selection:text-black">
            <a href="#home" class="sr-only focus:not-sr-only focus:fixed focus:z-[60] focus:top-3 focus:left-3 focus:px-4 focus:py-2 focus:bg-zinc-950">
                "Skip to content"
            </a>
            <Navbar />

            <main>
                <section id="home" tabindex="-1" class="hero-section relative pt-28 sm:pt-36 pb-16 px-5 sm:px-6 min-h-[85vh] flex items-center justify-center">
                    <MiningHero />
                </section>

                <Projects />
                <Experience />

                <section id="contact" aria-labelledby="contact-title" class="py-24 px-6 border-t border-orange-500/20 bg-zinc-900/40">
                    <h2 id="contact-title" class="max-w-xl mx-auto text-center mb-10 text-xl sm:text-2xl font-bold text-white uppercase tracking-widest">
                        "// Broadcast_Tx"
                    </h2>
                    <Contact />
                </section>

                <BlockPit />
            </main>
            <Footer />
        </div>
    }
}
