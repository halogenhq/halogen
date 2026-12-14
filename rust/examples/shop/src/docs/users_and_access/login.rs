//! The samples of docs/rust/users-and-access/login.md.

pub mod limit_failed_logins {
    //#region users-and-access/login/1
    use halogen::Panel;
    use halogen_react::React;
    use laravel::rate_limit::Limit;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .login_rate_limit(Limit::per_minute(10))
    }
    //#endregion users-and-access/login/1
}

pub mod make_every_attempt_take {
    //#region users-and-access/login/2
    use halogen::Panel;
    use halogen_react::React;
    use laravel::time::ToSpan;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .timebox(800.milliseconds())
    }
    //#endregion users-and-access/login/2
}
