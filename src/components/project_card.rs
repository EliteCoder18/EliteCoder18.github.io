use crate::models::{Project, ProjectIllustration};
use leptos::prelude::*;

#[component]
pub fn ProjectCard(project: Project) -> impl IntoView {
    view! {
        <article class="project-card" class:featured-project=project.illustration.is_some()>
            {project.illustration.map(|illustration| match illustration {
                ProjectIllustration::PaymentReview => view! {
                    <div aria-hidden="true" class="project-art review-art">
                        <div class="review-receipt">
                            <div class="review-receipt-heading"><span>"AWAAZ"</span><span>"PSBT"</span></div>
                            <p>"Payment review"</p>
                            <div class="review-receipt-row"><span>"Recipient"</span><span>"Verified"</span></div>
                            <div class="review-receipt-row"><span>"Amount"</span><span>"50,000 sats"</span></div>
                        </div>
                    </div>
                }.into_any(),
                ProjectIllustration::HardwareApproval => view! {
                    <div aria-hidden="true" class="project-art hardware-art">
                        <div class="hardware-device">
                            <span>"PRIME"</span>
                            <div class="hardware-display"><div></div><span>"Review"<br/>"payment"</span></div>
                            <span class="hardware-button"></span>
                        </div>
                    </div>
                }.into_any(),
            })}
            <div class="project-body">
                <div class="project-meta">
                    <span class="eyebrow">{project.category.label()}</span>
                    {project.note.map(|note| view! { <span class="project-note">{note}</span> })}
                </div>
                <h3>{project.title}</h3>
                <p class="project-description">{project.description}</p>
                <ul aria-label="Technologies" class="tech-list">
                    {project.tech_stack.iter().map(|&tech| view! { <li>{tech}</li> }).collect_view()}
                </ul>

                {project.repository.map(|url| view! {
                    <a href=url target="_blank" rel="noopener noreferrer"
                        aria-label=format!("View on GitHub: {}", project.title)
                        class="inline-link project-link">
                        "View on GitHub"<span aria-hidden="true">"↗"</span>
                    </a>
                })}
            </div>
        </article>
    }
}
