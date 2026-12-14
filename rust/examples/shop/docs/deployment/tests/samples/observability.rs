//! The test samples of docs/rust/deployment/observability.md.

mod act_event {
    //#region deployment/observability/3
    use halogen::events::Lockout;
    use laravel::event::{Event, listener};

    #[listener]
    pub async fn report_lockout(event: Event<Lockout>) {
        laravel::report(laravel::Error::msg(format!(
            "The login {} was locked out of {} from {}",
            event.login, event.panel, event.ip
        )));
    }
    //#endregion deployment/observability/3
}
