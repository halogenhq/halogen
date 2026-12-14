//! Themes as crates (T65.6): a stylesheet of token overrides, with the files it loads and its defaults, that a panel
//! layers over the renderer's stylesheet with [`Panel::theme_preset`](crate::Panel::theme_preset). The panel serves
//! the theme's files under `/vendor/{ID}/`, and its boot reads the stylesheet with Servo's CSS tokenizer (`cssparser`)
//! for the files and origins it loads.

use std::any::TypeId;
use std::collections::HashSet;
use std::sync::{Arc, OnceLock};

use cssparser::{
    AtRuleParser, CowRcStr, DeclarationParser, ParseError, Parser, ParserState, QualifiedRuleParser,
    RuleBodyItemParser, RuleBodyParser, StyleSheetParser, Token,
};
use laravel::auth::Authenticatable;
use laravel::embed::Embedded;
use serde::Serialize;

use crate::Colors;
use crate::csp::{ContentSecurityPolicy, Directive};
use crate::panel::AnyPanel;
use crate::plugin::{Source, content_hash, is_plain_name};
use crate::schema::Density;

/// A theme that a crate ships: a stylesheet of overrides of the design tokens under `:root`, `.dark` and each
/// `[data-halogen-density]`, with rules on the frozen `data-halogen-*` hooks, and the fonts and images it loads, all
/// embedded in the crate, which a panel layers over the renderer's stylesheet with
/// [`Panel::theme_preset`](crate::Panel::theme_preset):
///
/// ```ignore
/// pub struct Soft;
///
/// impl halogen::Theme for Soft {
///     const ID: &'static str = "soft-theme";
///     const ASSETS: Embedded = laravel::embed!("dist");
///     const DENSITY: Option<Density> = Some(Density::Compact);
///
///     fn colors() -> Colors {
///         Colors::new().primary("#7c3aed")
///     }
/// }
/// ```
///
/// A theme brings no components and no script. It holds in both modes and in every density, which
/// [`assert_theme_conforms`](crate::testing::assert_theme_conforms) checks, and ships only fonts whose licence lets
/// it redistribute them.
pub trait Theme: 'static {
    /// The theme's ID, a plain name such as `soft-theme`: the crate's name without `halogen-`, under which the panel
    /// serves [`ASSETS`](Self::ASSETS) at `/vendor/{ID}/`.
    const ID: &'static str;

    /// The theme's files, which `laravel::embed!` embeds: `theme.css`, its stylesheet, and the fonts, images and
    /// stylesheets that it loads by paths relative to it.
    const ASSETS: Embedded;

    /// The panel's density, unless the panel sets one with [`density`](crate::Panel::density).
    const DENSITY: Option<Density> = None;

    /// The colors that the theme derives from its brand colors, which apply after its stylesheet and before the
    /// panel's own [`colors`](crate::Panel::colors), each of which replaces the theme's.
    fn colors() -> Colors {
        Colors::new()
    }
}

/// The file of a theme's [`ASSETS`](Theme::ASSETS) that the page links.
pub(crate) const STYLESHEET: &str = "theme.css";

/// A theme that a panel layers over the renderer's stylesheet, erased of its type.
#[derive(Debug, Clone)]
pub(crate) struct Preset {
    type_id: TypeId,
    pub(crate) id: &'static str,
    /// The theme's type, which the boot's problems name.
    pub(crate) name: &'static str,
    pub(crate) assets: Embedded,
    pub(crate) density: Option<Density>,
    pub(crate) colors: Colors,
    /// The hash of its stylesheets, worked out once, as its files are the binary's.
    version: Arc<OnceLock<Option<String>>>,
}

impl Preset {
    pub(crate) fn of<T: Theme>() -> Self {
        Self {
            type_id: TypeId::of::<T>(),
            id: T::ID,
            name: crate::boot::short_name::<T>(),
            assets: T::ASSETS,
            density: T::DENSITY,
            colors: T::colors(),
            version: Arc::default(),
        }
    }

    /// Whether the preset is the theme `other`.
    pub(crate) fn is(&self, other: &Preset) -> bool {
        self.type_id == other.type_id
    }

    /// The URL of the theme's stylesheet, at its content hash.
    pub(crate) fn href(&self) -> String {
        laravel::url::vendor_asset(self.id, STYLESHEET)
    }

    /// The hash of the theme's stylesheets, `theme.css` and those that it imports from the theme's files, which
    /// joins the panel's Inertia version, so that a deploy that changes any of them reloads the open pages.
    pub(crate) fn version(&self) -> Option<String> {
        self.version
            .get_or_init(|| {
                self.assets.get(STYLESHEET)?;
                let (sheets, _) = self.stylesheets(&ContentSecurityPolicy::default());
                let hashes: String = sheets
                    .iter()
                    .filter_map(|sheet| self.assets.get(&sheet.path).map(content_hash))
                    .collect();
                Some(content_hash(hashes.as_bytes()))
            })
            .clone()
    }

    /// The theme's stylesheets as the browser applies them, those that `theme.css` imports from the theme's files
    /// before it, with what keeps them from loading under the panel's `csp`: an ID that isn't a plain name of its
    /// own, a stylesheet that isn't in the files, a path that leaves them or that isn't there, a path of the
    /// application's public directory, or an origin that `csp` doesn't allow for what loads from it.
    pub(crate) fn stylesheets(&self, csp: &ContentSecurityPolicy) -> (Vec<Sheet>, Vec<String>) {
        let mut problems = Vec::new();
        if !is_plain_name(self.id) || self.id == "halogen" || self.id.starts_with("halogen-") {
            problems.push(format!(
                "its ID `{}` isn't a plain name of its own, such as `soft-theme`: name it after its crate without \
                 `halogen-`, outside Halogen's `halogen` and its renderers' `halogen-{{id}}`",
                self.id
            ));
        }
        let mut sheets = Vec::new();
        if self.assets.get(STYLESHEET).is_none() {
            problems.push(format!(
                "its files have no `{STYLESHEET}`: embed the directory that holds it"
            ));
        } else {
            self.read(STYLESHEET, csp, &mut HashSet::new(), &mut sheets, &mut problems);
        }
        (sheets, problems)
    }

    /// Reads the stylesheet at `path` of the theme's files after the stylesheets it imports, into `sheets`.
    fn read(
        &self,
        path: &str,
        csp: &ContentSecurityPolicy,
        seen: &mut HashSet<String>,
        sheets: &mut Vec<Sheet>,
        problems: &mut Vec<String>,
    ) {
        if !seen.insert(path.to_owned()) {
            return;
        }
        let Some(css) = self.assets.get(path).and_then(|css| std::str::from_utf8(css).ok()) else {
            problems.push(format!("`{path}` isn't UTF-8"));
            return;
        };
        let sheet = Sheet::read(path, css);
        for (directive, url) in &sheet.urls {
            match locate(url) {
                Location::Inline | Location::Fragment => {}
                Location::Data if loads_data(csp, *directive, url) => {}
                Location::Data => problems.push(format!(
                    "`{path}` inlines a `data:` URL that the panel's Content Security Policy doesn't allow for `{}`: \
                     embed the file and load it by a path relative to `{path}`",
                    directive.name()
                )),
                Location::Origin if csp.allows(*directive, url) => {}
                Location::Origin => problems.push(format!(
                    "`{path}` loads `{url}` from an origin that the panel's Content Security Policy doesn't allow \
                     for `{}`: embed the file in the theme, or allow the origin with \
                     `content_security_policy(|csp| csp.add(Directive::{directive:?}, [..]))`",
                    directive.name()
                )),
                Location::Public => problems.push(format!(
                    "`{path}` loads `{url}` from the application's public directory, which a theme can't rely on: \
                     embed the file and load it by a path relative to `{path}`"
                )),
                Location::Relative => match resolve(path, url) {
                    Some(file) if self.assets.get(&file).is_some() => {
                        if *directive == Directive::StyleSrc {
                            self.read(&file, csp, seen, sheets, problems);
                        }
                    }
                    Some(file) => problems.push(format!(
                        "`{path}` loads `{url}`, but the theme's files have no `{file}`: embed it"
                    )),
                    None => problems.push(format!("`{path}` loads `{url}`, which is outside the theme's files")),
                },
            }
        }
        sheets.push(sheet);
    }
}

/// What keeps the panel's theme presets from loading, which the boot reports: each one's problems, two themes of
/// one ID, and a theme whose ID is the namespace of an asset module that the panel serves.
pub(crate) fn problems<U: Authenticatable + Serialize>(panel: &AnyPanel<U>) -> Vec<String> {
    let mut problems = Vec::new();
    let presets = &panel.branding.presets;
    for (index, preset) in presets.iter().enumerate() {
        let (_, own) = preset.stylesheets(&panel.http.content_security_policy);
        problems.extend(
            own.into_iter()
                .map(|problem| format!("the theme `{}`: {problem}", preset.name)),
        );
        if let Some(other) = presets[..index].iter().find(|other| other.id == preset.id) {
            problems.push(format!(
                "the themes `{}` and `{}` share the ID `{}`, which names the files the panel serves of each: give \
                 each an ID of its own",
                other.name, preset.name, preset.id
            ));
        }
        let module = panel
            .loaded_modules()
            .any(|module| matches!(module.source, Source::Embedded { namespace, .. } if namespace == preset.id));
        if module {
            problems.push(format!(
                "the theme `{}` and an asset module share the namespace `{}`, under which the panel serves the files \
                 of each: give the theme an ID of its own",
                preset.name, preset.id
            ));
        }
    }
    problems
}

/// Where a URL in a theme's stylesheet points.
#[derive(Debug, PartialEq, Eq)]
enum Location {
    /// No file, as `url()` with nothing in it.
    Inline,
    /// An element of the page, as an SVG filter's `url(#shadow)`.
    Fragment,
    /// The URL itself, `data:`.
    Data,
    /// Another origin, or a scheme of its own.
    Origin,
    /// A path of the application's public directory.
    Public,
    /// A path relative to the stylesheet, in the theme's files.
    Relative,
}

fn locate(url: &str) -> Location {
    let url = url.trim();
    let scheme = url
        .split_once(':')
        .is_some_and(|(scheme, _)| !scheme.is_empty() && !scheme.contains(['/', '?', '#']));
    match url {
        "" => Location::Inline,
        url if url.starts_with('#') => Location::Fragment,
        url if url.get(..5).is_some_and(|start| start.eq_ignore_ascii_case("data:")) => Location::Data,
        url if url.starts_with("//") || scheme => Location::Origin,
        url if url.starts_with('/') => Location::Public,
        _ => Location::Relative,
    }
}

/// The path that the relative `url` names from the stylesheet at `path`, or none when it leaves the theme's files.
fn resolve(path: &str, url: &str) -> Option<String> {
    let url = url.split(['?', '#']).next().unwrap_or_default();
    let mut segments: Vec<&str> = path.split('/').collect();
    segments.pop();
    for segment in url.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                segments.pop()?;
            }
            segment => segments.push(segment),
        }
    }
    Some(segments.join("/"))
}

/// Whether `csp` loads a `data:` URL for `directive`: images do by the policy's own `data:`, the rest only when the
/// host adds it.
fn loads_data(csp: &ContentSecurityPolicy, directive: Directive, url: &str) -> bool {
    directive == Directive::ImgSrc || csp.allows(directive, url)
}

/// What the checks read of a stylesheet: the custom properties of its style rules at the top level, every custom
/// property that it sets, and the URLs that it loads.
#[derive(Debug, Default)]
pub(crate) struct Sheet {
    /// The stylesheet's path in the theme's files, or the renderer's `app.css`.
    pub(crate) path: String,
    /// Each style rule outside any other rule and any at-rule, in order, with its selectors and custom properties.
    pub(crate) rules: Vec<Rule>,
    /// Every custom property that the stylesheet sets, in any rule.
    pub(crate) properties: Vec<String>,
    /// The URLs that the stylesheet loads, by the directive that the Content Security Policy loads each under:
    /// `@import`'s by `style-src`, a `@font-face` rule's `src` by `font-src` and every other `url()` by `img-src`.
    pub(crate) urls: Vec<(Directive, String)>,
}

/// A style rule at the top level of a stylesheet.
#[derive(Debug, Default)]
pub(crate) struct Rule {
    /// Each selector of the rule's list, without whitespace or quotes: `[data-halogen-density=compact]`.
    pub(crate) selectors: Vec<String>,
    /// The rule's custom properties and their values, without `!important`, in order.
    pub(crate) declarations: Vec<(String, String)>,
}

impl Sheet {
    pub(crate) fn read(path: &str, css: &str) -> Self {
        let mut sheet = Self {
            path: path.to_owned(),
            ..Self::default()
        };
        let mut input = Parser::new(css);
        let mut reader = Reader {
            sheet: &mut sheet,
            rule: None,
            font_face: false,
            nested: false,
        };
        // A rule that doesn't parse is skipped, as the browser skips it.
        for _ in StyleSheetParser::new(&mut input, &mut reader) {}
        sheet
    }
}

/// Reads a stylesheet's rules, or a rule's body, into its [`Sheet`].
struct Reader<'a> {
    sheet: &'a mut Sheet,
    /// The top-level style rule whose declarations are being read, by its index.
    rule: Option<usize>,
    /// Whether the declarations being read are a `@font-face` rule's, whose `src` loads fonts.
    font_face: bool,
    /// Whether the rules being read are inside another rule or an at-rule.
    nested: bool,
}

impl Reader<'_> {
    /// Reads the body of a rule, `input`, with the declarations going to `rule`.
    fn body(&mut self, input: &mut Parser<'_>, rule: Option<usize>, font_face: bool) {
        let mut reader = Reader {
            sheet: &mut *self.sheet,
            rule,
            font_face,
            nested: true,
        };
        let body: RuleBodyParser<'_, '_, Reader<'_>, (), ()> = RuleBodyParser::new(input, &mut reader);
        for _ in body {}
    }
}

/// The at-rules that the checks read.
enum AtRule {
    Import(Option<String>),
    FontFace,
    Other,
}

impl<'i> QualifiedRuleParser<'i> for Reader<'_> {
    type Prelude = Vec<String>;
    type QualifiedRule = ();
    type Error = ();

    fn parse_prelude(&mut self, input: &mut Parser<'i>) -> Result<Vec<String>, ParseError<()>> {
        let start = input.position();
        while input.next().is_ok() {}
        let selectors = input.slice_from(start).split(',').map(|selector| {
            selector
                .chars()
                .filter(|char| !char.is_whitespace() && !matches!(char, '\'' | '"'))
                .collect()
        });
        Ok(selectors.collect())
    }

    fn parse_block(
        &mut self,
        selectors: Vec<String>,
        _start: &ParserState,
        input: &mut Parser<'i>,
    ) -> Result<(), ParseError<()>> {
        let rule = (!self.nested).then(|| {
            self.sheet.rules.push(Rule {
                selectors,
                declarations: Vec::new(),
            });
            self.sheet.rules.len() - 1
        });
        self.body(input, rule, false);
        Ok(())
    }
}

impl<'i> AtRuleParser<'i> for Reader<'_> {
    type Prelude = AtRule;
    type AtRule = ();
    type Error = ();

    fn parse_prelude(&mut self, name: CowRcStr<'i>, input: &mut Parser<'i>) -> Result<AtRule, ParseError<()>> {
        let rule = match &*name {
            name if name.eq_ignore_ascii_case("import") => AtRule::Import(import_url(input)),
            name if name.eq_ignore_ascii_case("font-face") => AtRule::FontFace,
            _ => AtRule::Other,
        };
        while input.next().is_ok() {}
        Ok(rule)
    }

    fn rule_without_block(&mut self, rule: AtRule, _start: &ParserState) -> Result<(), ()> {
        if let AtRule::Import(Some(url)) = rule {
            self.sheet.urls.push((Directive::StyleSrc, url));
        }
        Ok(())
    }

    fn parse_block(
        &mut self,
        rule: AtRule,
        _start: &ParserState,
        input: &mut Parser<'i>,
    ) -> Result<(), ParseError<()>> {
        self.body(input, None, matches!(rule, AtRule::FontFace));
        Ok(())
    }
}

impl<'i> DeclarationParser<'i> for Reader<'_> {
    type Declaration = ();
    type Error = ();

    fn parse_value(
        &mut self,
        name: CowRcStr<'i>,
        input: &mut Parser<'i>,
        _start: &ParserState,
    ) -> Result<(), ParseError<()>> {
        let start = input.position();
        let directive = match self.font_face && name.eq_ignore_ascii_case("src") {
            true => Directive::FontSrc,
            false => Directive::ImgSrc,
        };
        let mut urls = Vec::new();
        collect_urls(input, &mut urls);
        self.sheet.urls.extend(urls.into_iter().map(|url| (directive, url)));
        if name.starts_with("--") {
            let value = input.slice_from(start).trim();
            let value = match value.rsplit_once('!') {
                Some((value, important)) if important.trim().eq_ignore_ascii_case("important") => value.trim_end(),
                _ => value,
            };
            self.sheet.properties.push(name.to_string());
            if let Some(rule) = self.rule {
                self.sheet.rules[rule]
                    .declarations
                    .push((name.to_string(), value.to_owned()));
            }
        }
        Ok(())
    }
}

impl<'i> RuleBodyItemParser<'i, (), ()> for Reader<'_> {
    fn parse_declarations(&self) -> bool {
        true
    }

    fn parse_qualified(&self) -> bool {
        true
    }
}

/// The URL of an `@import` rule's prelude: `url(theme.css)`, `url("theme.css")` or `"theme.css"`.
fn import_url(input: &mut Parser<'_>) -> Option<String> {
    match input.next().ok()?.clone() {
        Token::UnquotedUrl(url) | Token::QuotedString(url) => Some(url.to_string()),
        Token::Function(name) if name.eq_ignore_ascii_case("url") => input
            .parse_nested_block(|input| -> Result<String, ParseError<()>> { Ok(input.expect_string()?.to_string()) })
            .ok(),
        _ => None,
    }
}

/// Adds the URLs in the rest of `input`, in functions and blocks too, to `urls`.
fn collect_urls(input: &mut Parser<'_>, urls: &mut Vec<String>) {
    while let Ok(token) = input.next() {
        match token.clone() {
            Token::UnquotedUrl(url) => urls.push(url.to_string()),
            Token::Function(name) if name.eq_ignore_ascii_case("url") || name.eq_ignore_ascii_case("src") => {
                let _ = input.parse_nested_block(|input| -> Result<(), ParseError<()>> {
                    if let Ok(url) = input.expect_string() {
                        urls.push(url.to_string());
                    }
                    while input.next().is_ok() {}
                    Ok(())
                });
            }
            Token::Function(_) | Token::ParenthesisBlock | Token::SquareBracketBlock | Token::CurlyBracketBlock => {
                let _ = input.parse_nested_block(|input| -> Result<(), ParseError<()>> {
                    collect_urls(input, urls);
                    Ok(())
                });
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOFT: Embedded = laravel::embed!("tests/support/themes/soft");
    const BROKEN: Embedded = laravel::embed!("tests/support/themes/broken");

    fn preset(id: &'static str, assets: Embedded) -> Preset {
        Preset {
            type_id: TypeId::of::<()>(),
            id,
            name: "Fixture",
            assets,
            density: None,
            colors: Colors::new(),
            version: Arc::default(),
        }
    }

    #[test]
    fn a_relative_url_resolves_inside_the_themes_files() {
        assert_eq!(
            resolve("theme.css", "./fonts/serif.woff2?v=1").as_deref(),
            Some("fonts/serif.woff2")
        );
        assert_eq!(
            resolve("css/print.css", "../shared/./tokens.css").as_deref(),
            Some("shared/tokens.css")
        );
        assert_eq!(resolve("theme.css", "../outside.css"), None);
    }

    #[test]
    fn a_stylesheet_is_read_for_its_token_rules_and_the_urls_it_loads() {
        let sheet = Sheet::read(
            "theme.css",
            r#"@import url("base.css");
            @layer theme { :root { --font-sans: Inter; } }
            @font-face { font-family: Soft; src: url(fonts/soft.woff2) format("woff2"); }
            :root, :host { --radius: 0.75rem; --primary: #6d28d9 !important; }
            [data-halogen-density="compact"] { --row-h: 2.25rem; }
            [data-halogen-sidebar] { background: url('images/grain.svg'); --sidebar: #fbfaff; }
            @media (pointer: coarse) { :root { --row-h: 3rem; } }"#,
        );
        let rules: Vec<String> = sheet
            .rules
            .iter()
            .map(|rule| {
                let declarations: Vec<String> = rule
                    .declarations
                    .iter()
                    .map(|(name, value)| format!("{name}: {value}"))
                    .collect();
                format!("{} {{ {} }}", rule.selectors.join(", "), declarations.join("; "))
            })
            .collect();
        assert_eq!(
            rules,
            [
                ":root, :host { --radius: 0.75rem; --primary: #6d28d9 }",
                "[data-halogen-density=compact] { --row-h: 2.25rem }",
                "[data-halogen-sidebar] { --sidebar: #fbfaff }",
            ]
        );
        assert_eq!(
            sheet.properties,
            [
                "--font-sans",
                "--radius",
                "--primary",
                "--row-h",
                "--sidebar",
                "--row-h"
            ]
        );
        assert_eq!(
            sheet.urls,
            [
                (Directive::StyleSrc, "base.css".to_owned()),
                (Directive::FontSrc, "fonts/soft.woff2".to_owned()),
                (Directive::ImgSrc, "images/grain.svg".to_owned()),
            ]
        );
    }

    #[test]
    fn a_url_is_a_file_of_the_theme_the_public_directory_or_another_origin() {
        assert_eq!(locate("fonts/soft.woff2"), Location::Relative);
        assert_eq!(locate("../soft.woff2"), Location::Relative);
        assert_eq!(locate("/fonts/soft.woff2"), Location::Public);
        assert_eq!(locate("https://fonts.example.com/soft.woff2"), Location::Origin);
        assert_eq!(locate("//fonts.example.com/soft.woff2"), Location::Origin);
        assert_eq!(locate("DATA:font/woff2;base64,AAAA"), Location::Data);
        assert_eq!(locate("#shadow"), Location::Fragment);
        assert_eq!(locate(""), Location::Inline);
    }

    #[test]
    fn a_theme_loads_its_own_files_after_those_it_imports() {
        let (sheets, problems) = preset("soft-theme", SOFT).stylesheets(&ContentSecurityPolicy::default());
        assert_eq!(problems, Vec::<String>::new());
        let paths: Vec<&str> = sheets.iter().map(|sheet| sheet.path.as_str()).collect();
        assert_eq!(paths, ["density.css", "theme.css"]);
    }

    #[test]
    fn a_change_to_a_stylesheet_that_the_theme_imports_changes_its_version() {
        let version = |assets| {
            preset("imports", assets)
                .version()
                .expect("the theme has its stylesheet")
        };
        let before = version(laravel::embed!("tests/support/themes/imports"));
        let after = version(laravel::embed!("tests/support/themes/imports-changed"));
        assert_ne!(
            before, after,
            "the two themes differ in the stylesheet that `theme.css` imports alone"
        );
        assert_eq!(
            preset("empty", laravel::embed!("tests/support/themes/soft/fonts")).version(),
            None
        );
    }

    #[test]
    fn a_theme_that_loads_what_the_panel_cannot_serve_fails_the_boot() {
        let (_, problems) = preset("halogen-broken", BROKEN).stylesheets(&ContentSecurityPolicy::default());
        let expected = [
            "its ID `halogen-broken` isn't a plain name of its own",
            "`theme.css` loads `../outside.css`, which is outside the theme's files",
            "`theme.css` loads `https://fonts.example.com/broken.woff2` from an origin that the panel's Content \
             Security Policy doesn't allow for `font-src`",
            "`theme.css` inlines a `data:` URL that the panel's Content Security Policy doesn't allow for `font-src`",
            "`theme.css` loads `/fonts/broken.woff2` from the application's public directory",
            "`theme.css` loads `fonts/missing.woff2`, but the theme's files have no `fonts/missing.woff2`",
        ];
        assert_eq!(problems.len(), expected.len(), "{problems:#?}");
        for (problem, expected) in problems.iter().zip(expected) {
            assert!(problem.starts_with(expected), "{problem}");
        }
        // An origin that the host allows, and a theme without its stylesheet.
        let csp = ContentSecurityPolicy::default().add(Directive::FontSrc, ["https://fonts.example.com"]);
        let (_, problems) = preset("broken", BROKEN).stylesheets(&csp);
        assert!(
            !problems.iter().any(|problem| problem.contains("https://")),
            "{problems:#?}"
        );
        let (_, problems) = preset("empty", laravel::embed!("tests/support/themes/soft/fonts"))
            .stylesheets(&ContentSecurityPolicy::default());
        assert_eq!(
            problems,
            ["its files have no `theme.css`: embed the directory that holds it"]
        );
    }
}
