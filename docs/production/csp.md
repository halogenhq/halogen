---
title: Content Security Policy
description: Allow content sources under the panel’s Content Security Policy, collect violation reports and test policy changes before enforcing them.
type: how-to
related:
  - production/security
  - extending/asset-modules
  - extending/themes
  - production/realtime
  - production/observability
prerequisites:
  - production/security
---

Allow what your panel's own content loads, such as images from a CDN, under the strict Content Security Policy that every response of the panel carries, and find out what the policy refuses before your users do.

Before you start: [Security](security.md) explains what the policy protects against.

## Inspect the default policy

Every response of the panel carries this policy, with a nonce that changes on each request:

```text
default-src 'self'; script-src 'nonce-…' 'strict-dynamic'; style-src 'self' 'nonce-…';
style-src-elem 'self' 'nonce-…'; style-src-attr 'unsafe-inline'; img-src 'self' data: blob:;
font-src 'self'; connect-src 'self'; object-src 'none'; base-uri 'none'; form-action 'self';
frame-ancestors 'self'
```

- **Scripts** run only when they carry the request's nonce, or when a script that carries it loads them, through `'strict-dynamic'`. That is how an [asset module](../extending/asset-modules.md) runs with no source of its own in the policy. There is no `'unsafe-eval'`: the panel evaluates its forms' conditions with an interpreter, never as code. A rich editor's custom block preview is HTML the editor inserts, so neither a `<script>` in it nor an inline event handler ever runs.
- **Stylesheets** come from the panel's origin: Halogen's own, a [custom theme](../extending/themes.md), the fonts' stylesheet and those of `Panel::font`. A `<style>` element that the renderer adds as it runs carries the nonce that the page's `<meta property="csp-nonce">` holds. `'unsafe-inline'` covers `style` attributes alone, in `style-src-attr`, which the components use to place and size what they draw, since a nonce can't apply to an attribute.
- **Connections** go to the panel's origin, and to the Reverb server's origin in a panel that [broadcasts](realtime.md#let-the-browsers-connect), which the panel adds itself.
- **Framing** is allowed from the panel's own origin alone.

The framework's own error pages, its debug page included, carry the request's nonce, so they render under the policy as every other page does.

## Allow the sources your content needs

`content_security_policy` adds sources to a directive, after the panel's own. Shop's product images come from its CDN:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;
use halogen::csp::Directive;
use halogen_react::React;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .content_security_policy(|csp| {
            csp.add(Directive::ImgSrc, ["https://cdn.shop.example.com"])
        })
}
# fn main() {}
```

The policy's `img-src` then reads `'self' data: blob: https://cdn.shop.example.com`. Each source is one origin, scheme or keyword:

| `Directive` | Directive | Use it for |
|---|---|---|
| `ScriptSrc` | `script-src` | Rarely: browsers that know `'strict-dynamic'` ignore host sources here |
| `StyleSrc` | `style-src` and `style-src-elem` | A stylesheet on another origin, such as a map's |
| `ImgSrc` | `img-src` | Images from a CDN or a bucket, such as avatars |
| `FontSrc` | `font-src` | Fonts a stylesheet loads from another origin |
| `ConnectSrc` | `connect-src` | An API a custom component calls |
| `MediaSrc` | `media-src` | Audio and video |
| `FrameSrc` | `frame-src` | Pages the panel embeds, such as a video player |
| `WorkerSrc` | `worker-src` | Web workers |
| `FrameAncestors` | `frame-ancestors` | Pages that may embed the panel, such as an intranet |

`add` panics as the panel is built on a source that is empty or holds whitespace, `;` or `,`, on `'unsafe-eval'`, `'unsafe-inline'`, `'unsafe-hashes'` or `*` in `script-src`, and on `'unsafe-inline'` in `style-src`. The panel's scripts and style elements stay nonced whatever you add.

## Give your own code the nonce

The panel's middleware runs once the policy is in place, so a middleware of yours added with `Panel::middleware` reads the request's nonce with `laravel::view::csp_nonce()` for a script of its own.

A component of an asset module that adds a `<style>` element gives it the page's nonce, or the browser drops it:

```tsx {title="resources/js/components/stock-chart.tsx"}
const nonce = document.querySelector<HTMLMetaElement>('meta[property="csp-nonce"]')?.nonce;

const style = document.createElement('style');
if (nonce) style.nonce = nonce;
style.textContent = '.stock-chart { min-height: 12rem; }';
document.head.append(style);
```

## Collect violation reports

`report_to_panel` asks browsers to report each violation to the panel's own `POST /admin/csp-reports`:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;
use halogen::csp::Directive;
use halogen_react::React;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .content_security_policy(|csp| {
            csp.add(Directive::ImgSrc, ["https://cdn.shop.example.com"])
                .report_to_panel()
        })
}
# fn main() {}
```

The route logs violations at `warn` as "Panel Content Security Policy violation". It records the document URL, directive, blocked URL, script location and disposition. It removes query strings and fragments from URLs and omits samples of blocked code. URL paths remain in the log, so keep secrets out of paths and restrict access to these logs.

The route requires neither cookies nor a CSRF token. It accepts at most 60 report requests per minute from one address, each at most 64 KiB. Each request logs at most 20 violations.

`report_to("https://reports.example.com/csp")` sends the reports to a reporting service instead. Either way, the policy names the endpoint twice: in `report-to`, which the `Reporting-Endpoints` header defines, and in `report-uri`, for browsers without the Reporting API.

## Roll out a stricter policy

Before a change that could make the policy refuse something the panel shows, such as an asset module that adds `<style>` elements or a source you mean to drop, run the policy in report-only mode:

1. Send it as `Content-Security-Policy-Report-Only` with `report_only()`, its reports going to `report_to_panel()` or `report_to(..)`. Browsers refuse nothing, and report what they would have refused.
2. Use every page for a while, the way the team does, and read the reports. Each names a directive and the source it would refuse.
3. Fix each source, by giving its `<style>` the nonce or by allowing its origin with `add`, until no more reports arrive.
4. Remove `report_only()`, and keep the reports on, to catch what a later change breaks.

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;
use halogen_react::React;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .content_security_policy(|csp| csp.report_only().report_to_panel())
}
# fn main() {}
```

Exercise your custom pages and components under the enforced policy too. Include CSP violations in your browser test assertions.

## Troubleshooting

### Images from a CDN show as broken

The browser refused their origin in `img-src`. Add it with `csp.add(Directive::ImgSrc, [..])`.

### A custom component's styles don't apply

Its `<style>` element has no nonce, and the browser dropped it. Give it the nonce from the page's `csp-nonce` meta tag.

### The panel won't load inside an intranet page

`frame-ancestors 'self'` refuses other origins. Add the intranet's origin with `Directive::FrameAncestors`.

### The live lists can't connect behind a proxy

A proxy or a CDN in front of the application sets its own policy without the Reverb origin. Allow that origin in the proxy's policy, or let the panel's policy through unchanged.

## See also

- Concept: [Security](security.md)
- Reference: [Asset modules](../extending/asset-modules.md)
- How-to: [Trace requests and audit security](observability.md)
- Reference: [Configuration and environment](../reference/configuration.md)
