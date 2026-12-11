---
title: Content Security Policy
description: Allow content sources under the panel’s Content Security Policy, collect violation reports and test policy changes before enforcing them.
type: how-to
related:
  - concepts/security
  - extending/asset-modules
  - extending/themes
  - deployment/realtime
  - deployment/observability
prerequisites:
  - concepts/security
---

Configure the content sources your panel needs and collect Content Security Policy reports before enforcing policy changes.

Before you start: [Security](../concepts/security.md) explains the panel's browser protections.

## Allow the sources your content needs

Add an origin through `Panel::content_security_policy`. This configuration allows product images from a CDN:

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

The source joins the existing `img-src` values. `add` extends a directive rather than replacing the panel's defaults.

| `Directive` | CSP directive | Content |
|---|---|---|
| `ScriptSrc` | `script-src` | Script sources; browsers supporting `'strict-dynamic'` ignore host allow-lists here. |
| `StyleSrc` | `style-src` and `style-src-elem` | External stylesheets. |
| `ImgSrc` | `img-src` | Images and avatars. |
| `FontSrc` | `font-src` | Font files. |
| `ConnectSrc` | `connect-src` | Fetches and connections from custom components. |
| `MediaSrc` | `media-src` | Audio and video. |
| `FrameSrc` | `frame-src` | Embedded pages. |
| `WorkerSrc` | `worker-src` | Web workers. |
| `FrameAncestors` | `frame-ancestors` | Origins allowed to embed the panel. |

Each source must be one nonempty origin, scheme or keyword without whitespace, `;` or `,`. Invalid sources panic during panel construction. `ScriptSrc` rejects `'unsafe-eval'`, `'unsafe-inline'`, `'unsafe-hashes'` and `*`; `StyleSrc` rejects `'unsafe-inline'`.

## Inspect the default policy

Panel responses carry this policy with a request-specific nonce:

```text
default-src 'self'; script-src 'nonce-…' 'strict-dynamic'; style-src 'self' 'nonce-…';
style-src-elem 'self' 'nonce-…'; style-src-attr 'unsafe-inline'; img-src 'self' data: blob:;
font-src 'self'; connect-src 'self'; object-src 'none'; base-uri 'none'; form-action 'self';
frame-ancestors 'self'
```

Scripts execute with the nonce or when loaded by a trusted nonced script through `'strict-dynamic'`. That lets [asset modules](../extending/asset-modules.md) load their dependencies. Form conditions use an interpreter rather than evaluating strings as code. A custom rich-editor block preview doesn't execute scripts or inline event handlers from its HTML.

Stylesheets load from the panel's origin. This includes the renderer's styles, a [custom theme](../extending/themes.md) and same-origin font stylesheets. Runtime `<style>` elements need the request's nonce. The separate `style-src-attr` directive permits the inline attributes used for component placement and sizing; element nonces can't authorize those attributes.

Connections default to the panel's origin. A broadcasting panel also allows its Reverb origin, as [Run realtime in production](realtime.md#let-the-browsers-connect) describes. Framing is restricted to the panel's origin unless you add ancestors. Framework error pages use the nonce too.

## Give your own code the nonce

Middleware registered through `Panel::middleware` runs inside the policy middleware and can read `laravel::view::csp_nonce()` when generating its own script tags.

In browser code, read the nonce from the page's meta element before inserting a style element:

```tsx {title="resources/js/components/stock-chart.tsx"}
const nonce = document.querySelector<HTMLMetaElement>('meta[property="csp-nonce"]')?.nonce;

const style = document.createElement('style');
if (nonce) style.nonce = nonce;
style.textContent = '.stock-chart { min-height: 12rem; }';
document.head.append(style);
```

Without that nonce, the default policy blocks the element.

## Collect violation reports

Enable the panel's reporting endpoint:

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

Browsers send reports to `POST /admin/csp-reports`. The endpoint logs at most 20 violations per request at `warn`, with the message "Panel Content Security Policy violation". Fields identify the document, directive, blocked URL, script location and disposition. Query strings, fragments and blocked-code samples are excluded. URL paths remain, so keep secrets out of paths and limit log access.

Reports don't require a session or CSRF token. The route permits 60 requests per minute per address, with a 64 KiB request-body limit. It accepts both Reporting API and legacy CSP report bodies.

To use an external collector, call `report_to("https://reports.example.com/csp")`. Both reporting modes emit `report-to` with a `Reporting-Endpoints` header and legacy `report-uri`.

## Roll out a stricter policy

Send the policy in report-only mode while you exercise the affected pages:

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

`report_only()` sends `Content-Security-Policy-Report-Only`: the browser reports violations without enforcing that policy. Visit the pages and components your users depend on, then use the reports to identify missing nonces or required origins. Fix those sources before removing `report_only()`.

Keep reporting enabled after enforcement, and test custom pages and components under the enforced policy in browser tests.

## Troubleshooting

### Images from a CDN show as broken

Inspect the browser's violation report. Add the image origin with `Directive::ImgSrc` if `img-src` blocks it.

### A custom component's styles don't apply

Give its runtime `<style>` element the nonce from `meta[property="csp-nonce"]`.

### The panel won't load inside an intranet page

Add the embedding origin through `Directive::FrameAncestors`. The default allows only the panel's own origin.

### The live lists can't connect behind a proxy

Inspect policies added by the proxy or CDN. Each enforced policy must permit the Reverb origin; adding it only to the panel's policy can't relax another policy.

## See also

- How-to: [Trace requests and audit security](observability.md)
- Reference: [Configuration and environment](../reference/configuration.md)
- Reference: [`Panel`](../panels/index.md)
