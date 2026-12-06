use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use leptos::task::spawn_local;
use serde::Serialize;

#[derive(Serialize)]
struct ContactForm {
    name: String,
    email: String,
    message: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SubmitStatus {
    Ready,
    Sending,
    Sent,
    Failed,
}

#[component]
pub fn Contact() -> impl IntoView {
    let (name, set_name) = signal(String::new());
    let (email, set_email) = signal(String::new());
    let (message, set_message) = signal(String::new());
    let (status, set_status) = signal(SubmitStatus::Ready);

    let on_submit = move |event: SubmitEvent| {
        event.prevent_default();

        if matches!(
            status.get_untracked(),
            SubmitStatus::Sending | SubmitStatus::Sent
        ) {
            return;
        }

        let payload = ContactForm {
            name: name.get_untracked(),
            email: email.get_untracked(),
            message: message.get_untracked(),
        };
        set_status.set(SubmitStatus::Sending);

        spawn_local(async move {
            let result = reqwest::Client::new()
                .post("https://formspree.io/f/mvzoepgp")
                .header("Accept", "application/json")
                .form(&payload)
                .send()
                .await;
            if result.is_ok_and(|response| response.status().is_success()) {
                set_name.set(String::new());
                set_email.set(String::new());
                set_message.set(String::new());
                set_status.set(SubmitStatus::Sent);
            } else {
                set_status.set(SubmitStatus::Failed);
            }
        });
    };

    view! {
        <form class="contact-form" on:submit=on_submit
            aria-busy=move || if status.get() == SubmitStatus::Sending { "true" } else { "false" }>
            <fieldset disabled=move || status.get() == SubmitStatus::Sending>
                <legend class="sr-only">"Your message"</legend>
                <div class="contact-fields">
                    <label for="contact-name">"Name"
                        <input id="contact-name" type="text" name="name" autocomplete="name" required
                            prop:value=name
                            on:input=move |event| {
                                set_name.set(event_target_value(&event));
                                set_status.set(SubmitStatus::Ready);
                            } />
                    </label>
                    <label for="contact-email">"Email"
                        <input id="contact-email" type="email" name="email" autocomplete="email" required
                            prop:value=email
                            on:input=move |event| {
                                set_email.set(event_target_value(&event));
                                set_status.set(SubmitStatus::Ready);
                            } />
                    </label>
                </div>
                <label for="contact-message">"Message"
                    <textarea id="contact-message" name="message" required rows="4"
                        prop:value=message
                        on:input=move |event| {
                            set_message.set(event_target_value(&event));
                            set_status.set(SubmitStatus::Ready);
                        } />
                </label>
                <button type="submit" class="button button-primary"
                    disabled=move || status.get() == SubmitStatus::Sent>
                    {move || match status.get() {
                        SubmitStatus::Sending => "Sending…",
                        SubmitStatus::Failed => "Try again",
                        SubmitStatus::Sent => "Message sent",
                        SubmitStatus::Ready => "Send message",
                    }}
                    <span aria-hidden="true">"↗"</span>
                </button>
            </fieldset>
            <p class="contact-feedback" role="status">
                {move || match status.get() {
                    SubmitStatus::Failed => "Your message couldn’t be sent. You can retry or email me directly.",
                    SubmitStatus::Sent => "Thanks for getting in touch.",
                    _ => "",
                }}
            </p>
        </form>
    }
}
