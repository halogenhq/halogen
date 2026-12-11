---
title: Configure Content Security Policy
description: Allow required content sources and collect policy reports before enforcement.
type: how-to
related:
  - deployment/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - concepts/schema-and-renderers
---

Configure the sources your content needs through the panel’s typed CSP builder. Read the [security boundaries](../concepts/security.md) before changing browser policy.

## Allow the sources your content needs

`content_security_policy` extends a directive through `add`. Supply individual nonempty sources without whitespace, semicolons or commas. Construction rejects malformed sources and unsafe script keywords or wildcard scripts; style sources reject unsafe inline elements.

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

## Inspect the default policy

The panel uses a request nonce and strict dynamic script loading. Asset modules inherit trust from their loading script. Form expressions run through an interpreter. Rich-editor block previews execute neither scripts nor inline handlers.

Stylesheets default to the same origin; runtime style elements need the nonce. Style attributes remain allowed for geometry. The policy limits objects, base URLs, forms and framing. Broadcasting adds the Reverb origin to connections. Framework error pages receive the nonce too.

```text
default-src 'self'; script-src 'nonce-…' 'strict-dynamic'; style-src 'self' 'nonce-…';
style-src-elem 'self' 'nonce-…'; style-src-attr 'unsafe-inline'; img-src 'self' data: blob:;
font-src 'self'; connect-src 'self'; object-src 'none'; base-uri 'none'; form-action 'self';
frame-ancestors 'self'
```

## Give your own code the nonce

Panel middleware runs inside CSP middleware and can read `laravel::view::csp_nonce()`. Browser code reads the nonce from the meta element before inserting runtime styles. Without it, the default policy blocks the style element.

```tsx {title="resources/js/components/stock-chart.tsx"}
const nonce = document.querySelector<HTMLMetaElement>('meta[property="csp-nonce"]')?.nonce;

const style = document.createElement('style');
if (nonce) style.nonce = nonce;
style.textContent = '.stock-chart { min-height: 12rem; }';
document.head.append(style);
```

## Collect violation reports

`report_to_panel()` accepts reports at the panel’s `csp-reports` route without a session or CSRF token. It allows 60 requests per minute per address and 64 KiB bodies, logs at most 20 violations per request and supports modern and legacy report formats.

Logs omit query strings, fragments and blocked-code samples but retain paths. Restrict access and keep secrets out of paths. `report_to(url)` selects an external collector; both forms emit modern and legacy reporting directives.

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

## Roll out a stricter policy

Use `report_only()` while exercising every affected workflow. Inspect missing nonces and required origins, correct them and remove report-only mode to enforce. Keep reports enabled and test custom components under the enforced policy.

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

## Troubleshooting

For blocked images, inspect `img-src` reports and allow the intended origin. Give runtime styles the nonce. Add an embedding origin through `FrameAncestors` where intended. A proxy’s independent policy must also allow connections; one permissive header cannot relax another enforced header.

## See also

- Reference: [Production checklist](checklist.md)
- Testing: [Test events and collaboration](../testing/events-and-notifications.md)
- Explanation: [Security boundaries and responsibilities](../concepts/security.md)
