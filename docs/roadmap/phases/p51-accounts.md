# P51: Accounts

- **Status:** in progress
- **Effort:** about 10 d (estimate)
- **Source:** `docs/research/v1-audit-2026-12-04.md` (section 3.16, AUTH-07–AUTH-13)

- **Milestone:** M6
- **Depends on:** P14 (auth pages and profile), P15 (step-up confirmation is MFA-aware), P34 (schema pages), P27 (virtual inputs)
- **Priority:** must-v1
- **Goal:** the account flows Filament and Nova ship beyond login and reset, on laravel-rust's own auth, mail and social primitives so tokens, signed links and sessions stay the framework's.

| Task | Scope | Owns | Status |
|---|---|---|---|
| T51.1 | **Registration (AUTH-07).** `Panel::registration::<RegisterPage>()` on a typed schema page, throttled, handing off to email verification, with a "Sign up" link on login; `make:halogen-page --registration`. Demo: the contributors' portal `/write` lets new contributors sign up. | `crates/halogen/src/auth/registration.rs` (new), `crates/halogen/src/http/handlers/registrations.rs` (new), `crates/halogen/src/routes.rs`, `packages/react/src/pages/Auth/Register.tsx` (new) | done |
| T51.2 | **Email change verification (AUTH-08).** A changed address waits aside until the user follows a signed link sent to it; the old address gets a notice with a revert link; the address changes only once verified, and an event is dispatched with its fake (D35). Demo: the profile's email change. | `crates/halogen/src/auth/email_change.rs` (new), `crates/halogen/src/http/handlers/email_changes.rs` (new), `crates/halogen/src/testing/email_change.rs` (new) | done |
| T51.3 | **Step-up confirmation (AUTH-09).** `Action::requires_password_confirmation()` and `Panel::password_confirmation(timeout)`: a confirm page that remembers the confirmation time in the session and, after P15, asks for the second factor instead of the password when the user has one. Demo: changing a staff member's role; Settings "Invite staff". | `crates/halogen/src/auth/confirmation.rs` (new), `crates/halogen/src/action/definition.rs`, `crates/halogen/src/http/handlers/password_confirmations.rs` (new) | done |
| T51.4 | **Social login (AUTH-10).** `Panel::social_login([Provider::github(), ..])` on `laravel::auth::social` (`LR/docs/social-login.md:24`), with account linking through a typed host callback and the panel's access check after it. Demo: staff sign in with GitHub. | `crates/halogen/src/auth/social.rs` (new), `crates/halogen/src/http/handlers/social_logins.rs` (new), `packages/react/src/pages/Auth/Login.tsx` | done |
| T51.5 | **Impersonation (AUTH-11).** `ImpersonateAction` under `can_impersonate` and `can_be_impersonated` policies, never admins by default; the impersonator kept in the session, a banner with "Stop impersonating", and started and stopped events with fakes. Demo: an Admin's row action on Staff to see a writer's view. | `crates/halogen/src/auth/impersonation.rs` (new), `crates/halogen/src/action/impersonate.rs` (new), `packages/react/src/components/impersonation-banner.tsx` (new) | done |
| T51.6 | **Guest panels and invitations (AUTH-12, AUTH-13).** `Panel::guest_access()` with `Option<&User>` policies for listing and viewing; a panel API to send its reset link from an action, a job or a command once U20 lands upstream. Demo: Settings "Invite staff" sends the invitee's own reset link; guest access goes in the coverage map's "Not placed" list unless the magazine needs a public page. | `crates/halogen/src/{panel,auth/invitation}.rs`, `crates/halogen/src/routes.rs` | blocked: guest access is built: `Panel::guest_access()` opens the lists and View pages to guests through `Option<&U>` on the `Resource` trait's read path, the handlers, the schemas, the navigation and the shared props, under policy methods and hooks that take `Option<&User>`, and a store-backed resource, whose store reads for a user, shows a guest nothing. The invitation API waits for U20, re-verified on 0.2.0 and on `0.x` at `eb0a7ab` on 2026-12-09 |
| T51.7 | **The account flows in the guide.** `panel.md` describes registration, email change verification, social login, impersonation and the password confirmation's page and timeout, `actions.md` `requires_password_confirmation()`, and `testing.md` `ConfirmsPasswords`, `AssertsImpersonation`, `ImpersonatesUsers` and `EmailChangeLinks`, each page rewritten whole. The coverage map links `actions.md#triggers` for the step-up until then. | `crates/halogen/docs/{panel,actions,testing}.md`, `examples/demo/README.md` | in progress: `panel.md` (with guest access, discussions' and collaboration's settings) and `testing.md` (with `assert_store_conforms` and the discussion and collaboration helpers) are rewritten; `actions.md` and the coverage map's link remain |
| T51.8 | **`ImpersonateAction` checked at boot.** On a panel without `impersonation()`, the action fails when it is authorized rather than at boot, since actions have no boot hook for a panel's features (`crates/halogen/src/action/impersonate.rs`). The boot should name the resource and the missing `impersonation()`. Demo: Staff's row action, whose panel has `impersonation()`. | `crates/halogen/src/action/impersonate.rs`, `crates/halogen/src/boot.rs` | done |

**Design notes**
- **Throttles and events from P46:** every new endpoint here uses P46's per-IP and per-login buckets and dispatches P46's typed security events.
- **No new token stores:** registration, email change and confirmation use laravel-rust's signed URLs and session; impersonation stores only the impersonator's key in the session.

**Acceptance**
- A registered contributor can't open the panel until verified (feature test).
- An email change leaves the old address in place until the new one is verified, and the revert link restores it (feature test).
- A role change without a recent confirmation redirects to the confirm page and resumes after it (E2E).
- An editor can't impersonate an admin, and stopping returns to the impersonator's own session (feature test).
