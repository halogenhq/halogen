use std::any::TypeId;
use std::collections::HashSet;
use std::sync::{Arc, OnceLock};

use cssparser::{
    AtRuleParser, CowRcStr, DeclarationParser, ParseError, Parser, ParserState, QualifiedRuleParser,
    RuleBodyItemParser, RuleBodyParser, StyleSheetParser, Token,
};
use laravel::embed::Embedded;

use crate::csp::{ContentSecurityPolicy, Directive};
use crate::hash::content_hash;
use crate::panel::AnyPanel;
use crate::plugin::{Source, is_plain_name};
use crate::schema::Density;
use crate::{Colors, PanelUser};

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
///     const CONTRACT: u32 = 3;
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
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a theme",
    label = "no `impl halogen::Theme` for this type",
    note = "implement `halogen::Theme` for `{Self}` with its `ID`, `CONTRACT` and `ASSETS`"
)]
pub trait Theme: 'static {
    /// The theme's ID, a plain name such as `soft-theme`: the crate's name without `halogen-`, under which the panel
    /// serves [`ASSETS`](Self::ASSETS) at `/vendor/{ID}/`.
    const ID: &'static str;

    /// The version of the theme contract that the theme targets, as a literal, such as `1`: the design tokens that it
    /// may set and the frozen `data-halogen-*` hooks that its rules may select. The panel fails to boot when this
    /// Halogen draws another version.
    const CONTRACT: u32;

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

pub(crate) const STYLESHEET: &str = "theme.css";

pub(crate) const CONTRACT: u32 = 3;

#[derive(Debug, Clone)]
pub(crate) struct Preset {
    type_id: TypeId,
    pub(crate) id: &'static str,
    pub(crate) name: &'static str,
    pub(crate) contract: u32,
    pub(crate) assets: Embedded,
    pub(crate) density: Option<Density>,
    pub(crate) colors: Colors,
    version: Arc<OnceLock<Option<String>>>,
}

impl Preset {
    pub(crate) fn of<T: Theme>() -> Self {
        Self {
            type_id: TypeId::of::<T>(),
            id: T::ID,
            name: crate::boot::short_name::<T>(),
            contract: T::CONTRACT,
            assets: T::ASSETS,
            density: T::DENSITY,
            colors: T::colors(),
            version: Arc::default(),
        }
    }

    pub(crate) fn is(&self, other: &Preset) -> bool {
        self.type_id == other.type_id
    }

    pub(crate) fn href(&self) -> String {
        laravel::url::vendor_asset(self.id, STYLESHEET)
    }

    pub(crate) fn contract_problem(&self) -> Option<String> {
        let theirs = self.contract;
        if theirs == CONTRACT {
            return None;
        }
        let fix = if theirs > CONTRACT {
            format!(
                "update Halogen to a release that draws version {theirs}, or take the theme's release for version {CONTRACT}"
            )
        } else {
            format!("update the theme to its release for version {CONTRACT}")
        };
        Some(format!(
            "it targets version {theirs} of the theme contract, but this Halogen draws version {CONTRACT}: {fix}"
        ))
    }

    pub(crate) fn version(&self) -> Option<String> {
        self.version
            .get_or_init(|| {
                self.assets.get(STYLESHEET)?;
                let (sheets, _) = self.stylesheets(&ContentSecurityPolicy::default());
                let hashes: String = sheets
                    .iter()
                    .filter_map(|sheet| self.assets.get(&sheet.path).map(content_hash))
                    .collect();
                Some(content_hash(hashes))
            })
            .clone()
    }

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
                     `content_security_policy(Directive::{directive:?}, [..])`",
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

pub(crate) fn problems<U: PanelUser>(panel: &AnyPanel<U>) -> Vec<String> {
    let mut problems = Vec::new();
    let presets = &panel.branding.presets;
    for (index, preset) in presets.iter().enumerate() {
        let (_, own) = preset.stylesheets(&panel.http.content_security_policy);
        problems.extend(
            preset
                .contract_problem()
                .into_iter()
                .chain(own)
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

#[derive(Debug, PartialEq, Eq)]
enum Location {
    Inline,
    Fragment,
    Data,
    Origin,
    Public,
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

fn loads_data(csp: &ContentSecurityPolicy, directive: Directive, url: &str) -> bool {
    directive == Directive::ImgSrc || csp.allows(directive, url)
}

#[derive(Debug, Default)]
pub(crate) struct Sheet {
    pub(crate) path: String,
    pub(crate) rules: Vec<Rule>,
    pub(crate) properties: Vec<String>,
    pub(crate) urls: Vec<(Directive, String)>,
    pub(crate) selected: Vec<Selected>,
}

/// What a rule's selector names of the page.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) enum Selected {
    Attribute(String),
    Class(String),
    Id(String),
    Element(String),
}

#[derive(Debug, Default)]
pub(crate) struct Rule {
    pub(crate) selectors: Vec<String>,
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
            block: Block::Style,
            nested: false,
        };
        // A rule that doesn't parse is skipped, as the browser skips it.
        for _ in StyleSheetParser::new(&mut input, &mut reader) {}
        sheet
    }
}

struct Reader<'a> {
    sheet: &'a mut Sheet,
    rule: Option<usize>,
    block: Block,
    nested: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Block {
    Style,
    FontFace,
    Keyframes,
}

impl Reader<'_> {
    fn body(&mut self, input: &mut Parser<'_>, rule: Option<usize>, block: Block) {
        let mut reader = Reader {
            sheet: &mut *self.sheet,
            rule,
            block,
            nested: true,
        };
        let body: RuleBodyParser<'_, '_, Reader<'_>, (), ()> = RuleBodyParser::new(input, &mut reader);
        for _ in body {}
    }
}

enum AtRule {
    Import(Option<String>),
    Block(Block),
}

impl<'i> QualifiedRuleParser<'i> for Reader<'_> {
    type Prelude = Vec<String>;
    type QualifiedRule = ();
    type Error = ();

    fn parse_prelude(&mut self, input: &mut Parser<'i>) -> Result<Vec<String>, ParseError<()>> {
        let start = input.position();
        // A keyframe's `from` names no element.
        if self.block == Block::Keyframes {
            while input.next().is_ok() {}
        } else {
            select(input, &mut self.sheet.selected);
        }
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
        self.body(input, rule, self.block);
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
            name if name.eq_ignore_ascii_case("font-face") => AtRule::Block(Block::FontFace),
            name if name.to_ascii_lowercase().ends_with("keyframes") => AtRule::Block(Block::Keyframes),
            _ => AtRule::Block(Block::Style),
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
        self.body(
            input,
            None,
            match rule {
                AtRule::Block(block) => block,
                AtRule::Import(_) => Block::Style,
            },
        );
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
        let directive = if self.block == Block::FontFace && name.eq_ignore_ascii_case("src") {
            Directive::FontSrc
        } else {
            Directive::ImgSrc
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

// The names that a selector reads of the page, with those inside `:is(..)`, `:not(..)` and the like.
fn select(input: &mut Parser<'_>, selected: &mut Vec<Selected>) {
    let (mut after_colon, mut after_dot) = (false, false);
    while let Ok(token) = input.next() {
        match token.clone() {
            Token::Colon => {
                after_colon = true;
                continue;
            }
            Token::Delim('.') => {
                after_dot = true;
                continue;
            }
            Token::Ident(name) if after_dot => selected.push(Selected::Class(name.to_string())),
            Token::Ident(name) if !after_colon => selected.push(Selected::Element(name.to_string())),
            Token::IDHash(name) | Token::Hash(name) => selected.push(Selected::Id(name.to_string())),
            Token::SquareBracketBlock => {
                let _ = input.parse_nested_block(|input| -> Result<(), ParseError<()>> {
                    selected.push(Selected::Attribute(input.expect_ident()?.to_string()));
                    Ok(())
                });
            }
            Token::Function(name)
                if SELECTOR_FUNCTIONS
                    .iter()
                    .any(|function| name.eq_ignore_ascii_case(function)) =>
            {
                let _ = input.parse_nested_block(|input| -> Result<(), ParseError<()>> {
                    select(input, selected);
                    Ok(())
                });
            }
            _ => {}
        }
        (after_colon, after_dot) = (false, false);
    }
}

const SELECTOR_FUNCTIONS: [&str; 6] = ["is", "not", "where", "has", "host", "host-context"];

fn import_url(input: &mut Parser<'_>) -> Option<String> {
    match input.next().ok()?.clone() {
        Token::UnquotedUrl(url) | Token::QuotedString(url) => Some(url.to_string()),
        Token::Function(name) if name.eq_ignore_ascii_case("url") => input
            .parse_nested_block(|input| -> Result<String, ParseError<()>> { Ok(input.expect_string()?.to_string()) })
            .ok(),
        _ => None,
    }
}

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
            contract: CONTRACT,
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
    fn a_rule_names_the_attributes_classes_ids_and_elements_that_it_selects() {
        let sheet = Sheet::read(
            "theme.css",
            r#"[data-halogen-card]:is(.dark, :not(#main)) > h2::before { color: inherit; }
            [data-halogen-sidebar]:nth-child(2n + 1):hover { & .brand { margin: 0; } }
            @media (width >= 40rem) { [data-slot='card'] * { margin: 0; } }
            @keyframes pulse { from { opacity: 0; } to { opacity: 1; } }"#,
        );
        let attribute = |name: &str| Selected::Attribute(name.to_owned());
        assert_eq!(
            sheet.selected,
            [
                attribute("data-halogen-card"),
                Selected::Class("dark".to_owned()),
                Selected::Id("main".to_owned()),
                Selected::Element("h2".to_owned()),
                attribute("data-halogen-sidebar"),
                Selected::Class("brand".to_owned()),
                attribute("data-slot"),
            ]
        );
    }

    #[test]
    fn a_theme_for_another_version_of_the_contract_says_how_to_match_it() {
        let targeting = |contract| Preset {
            contract,
            ..preset("soft-theme", SOFT)
        };
        assert_eq!(targeting(CONTRACT).contract_problem(), None);
        assert_eq!(
            targeting(1).contract_problem().as_deref(),
            Some(
                "it targets version 1 of the theme contract, but this Halogen draws version 3: update the theme to its \
                 release for version 3"
            )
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
