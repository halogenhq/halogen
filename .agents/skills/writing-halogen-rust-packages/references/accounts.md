# Guest pages

Paths start at `rust/halogen/src/` unless they name another directory.

In `accounts/pages.rs`, follow `Login`, `RequestPasswordReset` and `ResetPassword`. For `Registration`, see `accounts/registration.rs`. Each page declares typed input and builds its form from the supplied fields. Use `authenticate` for request checks on login and reset, and `register` for registration. Specialize routes by page and panel with paths from `AuthRoutes`. Keep validation in `accounts::validate`. Supply an explicit column through `unique_in` for uniqueness on a form without a model table.

- Check credentials and panel admission in `http/handlers/auth.rs` before logging in. Start a pending challenge for a user with an enabled factor. Otherwise record the login, dispatch the security event and redirect to the intended destination or the dashboard.
- Count failures for the normalized login on a network and for the whole network. `accounts::login_key` folds case and accents. Serialize the check, validation and failure count with a cache lock per network. Use `rate_limit::attempt` when every attempt counts. Return throttling as a field error.
- Use email for the password broker even when `LOGIN_FIELD` differs. In `http/handlers/password_resets.rs`, refuse a denied user inside the link callback so the broker can forget the token. Report delivery failures and keep the public reply uniform. Respect `Panel::timebox` on login and reset link requests.
- Check which events the guard dispatches. Emit each applicable attempt, failure, throttle and registration event once. With `without_login()`, leave sign-in to the host. Use an Inertia location response when sending a visit out of the panel to the host's login page.
- With `guard`, the host's guard alone says who the user is. Read nothing from the session guard, and end the login with `session.invalidate()`, since `Auth::logout` fails. Refuse at boot a feature that logs a user in, or that reads when they did.
