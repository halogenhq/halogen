# Routes, guards and accounts

Paths start at `go/` unless they name another directory.

Use `app.Bare` for the panel's routes (LG1). A host can have Inertia on its web group. Two Inertia middlewares would compare each visit against two asset versions, which can produce a loop of 409 responses.

`app.Middleware` gives the panel a pointer to the application's configuration. Wait for the router to ask for routes before reading `p.web.Web`. At that point the host has finished configuring cookie exceptions, session storage and CSRF protection.

Read `stack.go` from the outside in when deciding where a request can stop.

1. Wrap the response in `internal/compression` and set `Content-Security-Policy` inside it. Documents, JSON and SVG can use gzip. Skip streams of events, raster images, fonts and CSV downloads.
2. Take `EncryptCookies` and `StartSession` from the host. Add the panel's plain cookies to the exceptions. Put `panelsession.Write` ahead of `panelsession.Start` so writers acquire the session lock before loading data (D38).
3. Restore the user with the host's remember settings, or run the host's own `Guard` in place of the session guard and its checks. Never run it on a request held for maintenance. Run `panelsession.Loaded` and `panelsession.Ended` before Inertia and CSRF. An expired session can then produce a 401 for a JSON request, Inertia write or read-only visit. This lets the browser keep an unsaved form.
4. Resolve the locale. For a returning user admitted through a remember cookie, `recordRememberedLogin` dispatches `LoggedIn`. `caughtTenant` recovers the tenant segment when needed. Pass the view, shared props, version, error page and history settings to `inertia.Middleware`.
5. `rootView` supplies the panel on the request context. Collect toasts, enter the account scope and run the host's `ValidateCSRFToken` inside Inertia so an expired page can return with a toast. Run middleware added through `Panel.Middleware` last.

## Guards and session writes

In `routes.go` pick the guard by who can reach the endpoint. Use `open` for login, reset, the second-factor challenge and other guest routes. It skips `panelsession.Ended`. A list with `GuestAccess` still passes the `Opens` check. Distinguish a signed-in user from a member who passed panel access, any required second factor and email verification. `authorizeAccess` shares the decision for that user within the request.

Mount tenant resources and pages inside tenant identification. Name resource routes `halogen.<panel>.<slug>.<verb>` with `Prefix` and `Name`. Use `routeParams` for tenant parameters and put reads of a record under its key. Follow the option form routes when a literal segment would compete with `{record}/{child}`. Restrict the parameter with `routing.In`. Call `pg.resolve(r)` in shared handlers to resolve a nested resource under its parent.

Use `reading(route)` for JSON reads, uploads, broadcast channel authorization and conversation streams. A read can overlap a write. It leaves flash, toasts and the session expiry alone. A mutation during a read fails in tests and debug mode. In middleware shared by both kinds of request, check `halogen.IsSessionReadOnly` before writing.

`panelsession.Loaded` keeps what a write flashed for the tab that `X-Halogen-Tab` names, a minute at most, while another tab's request saves the session (`answers.go`).

Precognition and partial reloads normally only read the session. A user-driven filter visit can send `X-Halogen-Save-Session` to persist a change. Full visits age the flash. Use `precognitive(route)` for a panel endpoint that offers validation as the user types. The throttle allows 60 checks per minute. An unsupported route rejects a precognitive request with 400. A host registers its own validating routes with Laravel's `Precognitive`.

## Account flows

Expose account settings, user interfaces and events through `accounts`. Start with `accounts.NewRegistration`, `accounts.NewMultiFactorAuthentication` or `accounts.NewProvider`. Implement the flows in `internal/accountflows`. Share their session data with `halogentest` through `internal/accountsession`.

Constrain the user type when the caller chooses a feature. `Panel.SocialLogin` takes providers and requires `*U` to implement `accounts.HasSocialLogin[U]`. A missing `FindForSocialLogin` fails at compile time. Pass the panel's callback through the client in `social.Options` on both redirect and return. Two panels can use the same provider.

Check panel access and second factors on every sign-in path. Keep throttling and event order with the flow.

- Follow `events.go`. Dispatch `auth.AttemptingLogin` and then `auth.LoggedIn` or `auth.LoginFailed` for an attempt. A throttled attempt fires `auth.LoginThrottled` alone. Registration fires `auth.Registered` before login. Let `auth.Login` emit its own event once. Impersonation uses `event.Muted`.
- Fold case and accents with `accountflows.LoginKey`. Count attempts against a `rate.Limit` with `rate.Attempt` before checking the answer. When only failures count, use `cache.Lock` around the check and the hit. Otherwise concurrent requests could all pass.
- Take an email for password resets regardless of `LoginField`. Return an error from the link callback if panel access fails. Laravel can then discard the token without reporting a sent link.
