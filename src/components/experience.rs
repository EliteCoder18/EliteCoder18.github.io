use leptos::html::{Div, Span};
use leptos::leptos_dom::helpers::window_event_listener;
use leptos::prelude::*;

struct Role {
    date: &'static str,
    title: &'static str,
    context: &'static str,
    description: Option<&'static str>,
}

const ROLES: &[Role] = &[
    Role {
        date: "Sep 2026 – Present",
        title: "Developer Fellow",
        context: "Bitshala",
        description: Some(
            "Contribute to Bitcoin open-source infrastructure in Rust through Bitcoin Dev Kit and rust-esplora-client.",
        ),
    },
    Role {
        date: "May – Aug 2026",
        title: "Mentee at Bitcoin Dev Kit",
        context: "Summer of Bitcoin",
        description: Some(
            "Contributed CI automation and dependency testing for Bitcoin Dev Kit, helped fix no_std compatibility issues, and implemented asynchronous request pipelining for Esplora.",
        ),
    },
    Role {
        date: "2026",
        title: "Marketing Head",
        context: "Saturnalia TIET",
        description: Some(
            "Promoted from Core Member (Sep – Nov 2025) to Marketing Head in 2026. Led corporate partnerships and secured ₹4 lakh in cash sponsorship and a ₹17 lakh in-kind partnership.",
        ),
    },
    Role {
        date: "Jun 2025 – May 2026",
        title: "Mentor",
        context: "Frosh TIET",
        description: Some(
            "Guided more than 4,000 first-year students, helped organize more than 25 events, and led sponsorship efforts.",
        ),
    },
    Role {
        date: "Jan – Feb 2025",
        title: "Core Member",
        context: "URJA TIET",
        description: None,
    },
];

#[component]
pub fn Experience() -> impl IntoView {
    let timeline = NodeRef::<Div>::new();
    let dots: [NodeRef<Span>; ROLES.len()] = std::array::from_fn(|_| NodeRef::new());
    let (progress, set_progress) = signal(0.0);
    let (lit_dots, set_lit_dots) = signal(0);

    let update_timeline = move || {
        let Some(timeline) = timeline.get_untracked() else {
            return;
        };
        let Some(viewport_height) = window()
            .inner_height()
            .ok()
            .and_then(|height| height.as_f64())
        else {
            return;
        };
        let bounds = timeline.get_bounding_client_rect();
        if bounds.height() <= 0.0 {
            return;
        }

        let reveal_at = viewport_height * 0.65;
        let next_progress = ((reveal_at - bounds.top()) / bounds.height()).clamp(0.0, 1.0);
        let next_lit_dots = match next_progress {
            0.0 => 0,
            1.0 => dots.len(),
            _ => dots
                .iter()
                .filter_map(|dot| dot.get_untracked())
                .take_while(|dot| {
                    let marker = dot.get_bounding_client_rect();
                    marker.top() + marker.height() / 2.0 <= reveal_at
                })
                .count(),
        };
        if next_progress != progress.get_untracked() {
            set_progress.set(next_progress);
        }
        if next_lit_dots != lit_dots.get_untracked() {
            set_lit_dots.set(next_lit_dots);
        }
    };

    Effect::new(move |_| update_timeline());
    let scroll_listener = window_event_listener(leptos::ev::scroll, move |_| update_timeline());
    let resize_listener = window_event_listener(leptos::ev::resize, move |_| update_timeline());
    on_cleanup(move || {
        scroll_listener.remove();
        resize_listener.remove();
    });

    view! {
        <section id="experience" class="max-w-4xl mx-auto px-6 py-24">
            <div class="flex items-center gap-4 mb-16">
                <div class="h-px bg-zinc-800 flex-1"></div>
                <h2 class="text-2xl font-bold text-orange-500 uppercase tracking-widest">"// Execution_Log"</h2>
                <div class="h-px bg-zinc-800 flex-1"></div>
            </div>

            <div node_ref=timeline class="relative flex flex-col gap-12 border-l border-zinc-800 ml-3 md:ml-6">
                <span
                    class="execution-rail-fill"
                    aria-hidden="true"
                    style=move || format!("--timeline-progress: {}", progress.get())
                ></span>
                {ROLES.iter().enumerate().map(|(index, entry)| view! {
                    <div class="relative pl-8 md:pl-12 group">
                        <span node_ref=dots[index] class="execution-timeline-dot" class:is-lit=move || index < lit_dots.get() aria-hidden="true"></span>

                        // Content Card
                        <div class="flex flex-col sm:flex-row sm:justify-between sm:items-baseline mb-2">
                            <h3 class="text-xl font-bold text-white group-hover:text-orange-400 transition-colors">
                                {entry.title}
                            </h3>
                            <span class="font-mono text-xs text-zinc-500 border border-zinc-800 px-2 py-1 rounded mt-2 sm:mt-0">
                                {entry.date}
                            </span>
                        </div>

                        <div class="text-sm font-mono text-orange-500/80 mb-3">
                            "@" {entry.context}
                        </div>

                        {entry.description.map(|description| view! {
                            <p class="text-zinc-400 leading-relaxed text-sm max-w-2xl">
                                {description}
                            </p>
                        })}
                    </div>
                }).collect_view()}
            </div>
        </section>
    }
}
