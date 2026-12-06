use crate::models::Project;
use leptos::prelude::*;

#[component]
pub fn ProjectCard(project: Project) -> impl IntoView {
    view! {
        <article class="group flex flex-col bg-zinc-900/80 border border-zinc-700 hover:border-orange-500/60 focus-within:border-orange-500/60 transition-colors overflow-hidden">
            <div aria-hidden="true" class="h-1 bg-gradient-to-r from-orange-600/70 to-zinc-800"></div>

            <div class="flex flex-1 flex-col p-6">
                <div class="flex flex-wrap gap-x-4 gap-y-1 text-xs mb-4 border-b border-zinc-800 pb-3">
                    <span class="text-orange-400 uppercase tracking-wider">{project.category.label()}</span>
                    {project.note.map(|note| view! { <span class="text-zinc-300">{note}</span> })}
                </div>

                <h3 class="text-xl font-bold text-zinc-100">
                    <span aria-hidden="true" class="text-orange-500">{"> "}</span>{project.title}
                </h3>
                <p class="text-zinc-300 mt-3 text-sm leading-relaxed border-l-2 border-zinc-800 pl-4">
                    {project.description}
                </p>

                <ul aria-label="Technologies" class="flex flex-wrap gap-2 mt-5">
                    {project.tech_stack.iter().map(|&tech| {
                        view! {
                            <li class="text-xs bg-black/50 text-orange-200 px-2 py-1 border border-zinc-700/60 rounded-sm">
                                {tech}
                            </li>
                        }
                    }).collect_view()}
                </ul>

                {project.repository.map(|url| view! {
                    <div class="mt-auto pt-6">
                        <a
                            href=url
                            target="_blank"
                            rel="noopener noreferrer"
                            aria-label=format!("View {} on GitHub", project.title)
                            class="block text-center py-3 rounded-sm btn-magma text-sm"
                        >
                            "View on GitHub "<span aria-hidden="true">"↗"</span>
                        </a>
                    </div>
                })}
            </div>
        </article>
    }
}
