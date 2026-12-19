use laravel::http::header::{HeaderValue, VARY};
use laravel::http::{Middleware, Next};
use laravel::prelude::*;

use crate::panel::Theme;
use crate::schema::ThemeMode;

// The browser writes it.
pub(crate) const COOKIE: &str = "appearance";
// Firefox and Safari send no client hint for it.
pub(crate) const SCHEME_COOKIE: &str = "prefers_color_scheme";
const HINT: &str = "sec-ch-prefers-color-scheme";
const DARK: &str = "halogen.dark";
const APPEARANCE: &str = "halogen.appearance";

// The page paints in its theme without a script in `<head>` (D30).
pub(crate) struct HandleAppearance(pub Theme);

impl Middleware for HandleAppearance {
    fn handle(&self, request: Request, next: Next) -> impl Future<Output = laravel::Result<Response>> + Send {
        crate::macro_support::boxed(move || async move {
            let (choice, dark) = resolve(
                self.0,
                request.cookie(COOKIE).as_deref(),
                request.header(HINT),
                request.cookie(SCHEME_COOKIE).as_deref(),
            );
            laravel::context::add_hidden(DARK, dark);
            laravel::context::add_hidden(APPEARANCE, mode_name(choice));
            let mut response = next.run(request).await;
            let headers = response.headers_mut();
            headers.insert("accept-ch", HeaderValue::from_static(HINT));
            // One `Vary` header, which caches and the framework's test assertions read whole, after Inertia's own.
            let vary = headers
                .get_all(VARY)
                .iter()
                .filter_map(|value| value.to_str().ok())
                .chain([HINT])
                .collect::<Vec<_>>()
                .join(", ");
            if let Ok(vary) = HeaderValue::from_str(&vary) {
                headers.insert(VARY, vary);
            }
            Ok(response)
        })
    }
}

fn resolve(theme: Theme, cookie: Option<&str>, hint: Option<&str>, scheme: Option<&str>) -> (ThemeMode, bool) {
    let choice = match cookie {
        _ if !theme.has_switcher => theme.default_mode,
        Some("light") => ThemeMode::Light,
        Some("dark") => ThemeMode::Dark,
        Some("system") => ThemeMode::System,
        _ => theme.default_mode,
    };
    let dark = match choice {
        ThemeMode::Dark => true,
        ThemeMode::Light => false,
        ThemeMode::System => match hint {
            Some(hint) => hint.trim_matches('"') == "dark",
            None => scheme == Some("dark"),
        },
    };
    (choice, dark)
}

fn mode_name(mode: ThemeMode) -> &'static str {
    match mode {
        ThemeMode::Light => "light",
        ThemeMode::Dark => "dark",
        ThemeMode::System => "system",
    }
}

pub(crate) fn is_dark() -> bool {
    laravel::context::get_hidden(DARK).unwrap_or(false)
}

pub(crate) fn appearance() -> String {
    laravel::context::get_hidden(APPEARANCE).unwrap_or_else(|| "system".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn theme(default_mode: ThemeMode, has_switcher: bool) -> Theme {
        Theme {
            default_mode,
            has_switcher,
            color: None,
        }
    }

    #[test]
    fn the_cookie_chooses_unless_the_panel_has_no_switcher() {
        let switchable = theme(ThemeMode::System, true);
        assert_eq!(resolve(switchable, Some("dark"), None, None), (ThemeMode::Dark, true));
        assert_eq!(
            resolve(switchable, Some("light"), Some(r#""dark""#), None),
            (ThemeMode::Light, false)
        );
        let forced = theme(ThemeMode::Dark, false);
        assert_eq!(resolve(forced, Some("light"), None, None), (ThemeMode::Dark, true));
        let light = theme(ThemeMode::Light, false);
        assert_eq!(
            resolve(light, Some("dark"), Some(r#""dark""#), None),
            (ThemeMode::Light, false)
        );
    }

    #[test]
    fn a_user_who_has_not_chosen_gets_the_default_mode() {
        assert_eq!(
            resolve(theme(ThemeMode::Dark, true), None, None, None),
            (ThemeMode::Dark, true)
        );
        assert_eq!(
            resolve(theme(ThemeMode::Light, true), None, None, Some("dark")),
            (ThemeMode::Light, false)
        );
    }

    #[test]
    fn the_system_choice_follows_the_hint_or_else_the_scheme_the_bundle_found() {
        let system = theme(ThemeMode::System, true);
        assert!(resolve(system, Some("system"), Some(r#""dark""#), Some("light")).1);
        assert!(!resolve(system, None, Some(r#""light""#), Some("dark")).1);
        assert_eq!(resolve(system, None, None, Some("dark")), (ThemeMode::System, true));
        assert_eq!(resolve(system, None, None, None), (ThemeMode::System, false));
    }
}
