//! The samples of docs/rust/users-and-access/registration.md.

pub mod generate_registration_page {
    //#region users-and-access/registration/2
    use halogen::auth::{NewAccount, Registration, RegistrationFields};
    use halogen::form::Form;
    use halogen::json::Value;
    use laravel::http::Request;
    use laravel::model::create;
    use laravel::validation::InvalidInput;

    use crate::models::{Role, User};

    /// The address every member of the team has.
    const TEAM_DOMAIN: &str = "@example.com";

    /// The sign-up page, where a new colleague creates their account with their work
    /// address.
    pub struct RegisterPage;

    impl Registration for RegisterPage {
        type User = User;
        type Data = ();

        fn form(form: Form<()>, fields: RegistrationFields<()>) -> Form<()> {
            let RegistrationFields {
                name,
                login,
                password,
                password_confirmation,
            } = fields;
            form.components((
                name,
                // One address opens one account, whatever its case.
                login
                    .dehydrate_state_with(|email| match email {
                        Value::String(email) => Value::String(email.to_lowercase()),
                        other => other,
                    })
                    .unique_in(User::email),
                password,
                password_confirmation,
            ))
        }

        async fn register(
            account: NewAccount<()>,
            _request: &Request,
        ) -> laravel::Result<User> {
            if !account.login.ends_with(TEAM_DOMAIN) {
                return Err(InvalidInput::new()
                    .with("email", "Sign up with your work address.")
                    .into());
            }
            create!(User {
                name: &account.name,
                email: &account.login,
                password: account.password.as_str(),
                role: Role::Staff,
            })
            .await
        }
    }
    //#endregion users-and-access/registration/2
}

pub mod register_page_verification_gate {
    //#region users-and-access/registration/3
    use halogen::Panel;
    use halogen_react::React;
    use laravel::auth::policy;

    use crate::models::{Role, User};

    pub struct TeamPolicy;

    #[policy]
    impl TeamPolicy {
        pub fn view_panel(user: &User) -> bool {
            matches!(user.role, Role::Admin | Role::Staff)
        }
    }

    pub fn with_registration<P: halogen::auth::Registration<User = User>>() -> Panel<User>
    {
        Panel::new(TeamPolicy::view_panel)
            .renderer::<React>()
            .registration::<P>()
            .email_verification()
    }
    //#endregion users-and-access/registration/3
}

pub mod collect_additional_requirements {
    //#region users-and-access/registration/4
    use halogen::Input;
    use halogen::auth::{NewAccount, Registration, RegistrationFields};
    use halogen::form::{Checkbox, Form};
    use laravel::http::Request;
    use laravel::model::create;
    use serde::{Deserialize, Serialize};

    use crate::models::{Role, User};

    /// What the sign-up asks for beyond the account.
    #[derive(Input, Serialize, Deserialize)]
    pub struct TeamRules {
        pub accepts_rules: bool,
    }

    pub struct RegisterPage;

    impl Registration for RegisterPage {
        type User = User;
        type Data = TeamRules;

        fn form(
            form: Form<TeamRules>,
            fields: RegistrationFields<TeamRules>,
        ) -> Form<TeamRules> {
            let RegistrationFields {
                name,
                login,
                password,
                password_confirmation,
            } = fields;
            form.components((
                name,
                login
                    .helper_text(
                        "Your work address, which receives the link to verify it.",
                    )
                    .ends_with(["@example.com"])
                    .unique_in(User::email),
                password,
                password_confirmation,
                Checkbox::new(TeamRules::accepts_rules)
                    .label("I've read the team's rules for handling customers' data")
                    .accepted(),
            ))
        }

        async fn register(
            account: NewAccount<TeamRules>,
            _request: &Request,
        ) -> laravel::Result<User> {
            create!(User {
                name: &account.name,
                email: &account.login,
                password: account.password.as_str(),
                role: Role::Staff,
            })
            .await
        }
    }
    //#endregion users-and-access/registration/4
}
