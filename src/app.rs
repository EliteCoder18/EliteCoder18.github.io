use leptos::prelude::*;

use crate::components::contact_form::Contact;
use crate::components::experience::Experience;
use crate::components::footer::Footer;
use crate::components::hero::Hero;
use crate::components::navbar::Navbar;
use crate::components::projects::Projects;
use crate::components::toolkit::Toolkit;
use crate::components::writing::Writing;

#[component]
pub fn App() -> impl IntoView {
    view! {
        <a href="#home" class="skip-link">"Skip to content"</a>
        <Navbar />
        <main>
            <Hero />
            <Projects />
            <Experience />
            <Writing />
            <Toolkit />
            <section id="contact" aria-labelledby="contact-title" class="section-shell contact-section">
                <div>
                    <p class="eyebrow">"Contact"</p>
                    <h2 id="contact-title" class="section-title">"Let's talk."</h2>
                    <p class="section-copy">
                        "I’m interested in Bitcoin open source, Rust systems work, and research collaborations."
                    </p>
                    <a class="inline-link" href="mailto:rishitmodi338@gmail.com">"rishitmodi338@gmail.com"</a>
                </div>
                <Contact />
            </section>
        </main>
        <Footer />
    }
}
