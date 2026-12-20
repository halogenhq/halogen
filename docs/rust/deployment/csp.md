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

Allow product images from a CDN while keeping the panel's default restrictions on scripts and styles. Review the [security boundaries](../concepts/security.md) and collect browser reports before enforcing a change.

## Allow the sources your content needs

Import `Directive` from `halogen::csp`. In `panel()`, `content_security_policy` takes a directive and the sources to allow in it, beside the panel's own. This permits images from the store's CDN without adding that host to other directives.

::include[../../../rust/examples/shop/docs/deployment/src/csp.rs#deployment/csp/1]{meta='title="src/admin/mod.rs"'}

Each call adds to the calls before it, so call it once per directive. A plugin's sources join yours, and neither can remove the other's.

Pass one source per string. Empty strings, whitespace, semicolons and commas cause a panic. `ScriptSrc` also rejects `'unsafe-eval'`, `'unsafe-inline'`, `'unsafe-hashes'` and `*`. `StyleSrc` rejects `'unsafe-inline'` for style elements.

| `Directive` | CSP directive | Content |
|---|---|---|
| `ScriptSrc` | `script-src` | Scripts where the browser honors host sources. |
| `StyleSrc` | `style-src` and `style-src-elem` | Stylesheet loads and style elements. |
| `ImgSrc` | `img-src` | Product photos, avatars and other images. |
| `FontSrc` | `font-src` | Web fonts. |
| `ConnectSrc` | `connect-src` | Requests and socket connections. |
| `MediaSrc` | `media-src` | Audio and video sources. |
| `FrameSrc` | `frame-src` | Pages embedded inside the panel. |
| `WorkerSrc` | `worker-src` | Worker scripts. |
| `FrameAncestors` | `frame-ancestors` | Sites that may embed this panel. |

## Inspect the default policy

The panel generates a nonce for each request. With `'strict-dynamic'`, browsers follow trust from the loading script to its asset modules and ignore script host lists. Form expressions use an interpreter. Rich-editor block previews don't run scripts or inline handlers.

```text
default-src 'self'; script-src 'nonce-…' 'strict-dynamic'; style-src 'self' 'nonce-…';
style-src-elem 'self' 'nonce-…'; style-src-attr 'unsafe-inline'; img-src 'self' data: blob:;
font-src 'self'; connect-src 'self'; object-src 'none'; base-uri 'none'; form-action 'self';
frame-ancestors 'self'
```

Stylesheets start on the same origin. Runtime style elements need the nonce. Style attributes support layout measurements. The policy also restricts forms and framing and disables objects and base URLs. Broadcasting adds the Reverb origin to `connect-src`.

## Give your own code the nonce

Panel middleware runs inside CSP middleware. Read `laravel::view::csp_nonce()` there. Framework error pages also receive the nonce. In browser code, copy it from the meta element onto a style before appending it.

```tsx {title="resources/js/components/stock-chart.tsx"}
const nonce = document.querySelector<HTMLMetaElement>('meta[property="csp-nonce"]')?.nonce;

const style = document.createElement('style');
if (nonce) style.nonce = nonce;
style.textContent = '.stock-chart { min-height: 12rem; }';
document.head.append(style);
```

## Collect violation reports

Keep the CDN's source and call `content_security_policy_report_to_panel()` to send violations to `POST /admin/csp-reports` on this panel.

::include[../../../rust/examples/shop/docs/deployment/src/csp.rs#deployment/csp/4]{meta='title="src/admin/mod.rs"'}

The route accepts modern and legacy reports without a session or CSRF token. It allows 60 requests per minute per network, an IPv4 address or an IPv6 `/64`, and bodies up to 64 KiB. Each request logs at most 20 violations.

Logs omit query strings, fragments and blocked code samples. Paths remain, so restrict log access and keep secrets out of paths.

For an external collector, call `content_security_policy_report_to(url)` instead. Both supply modern and legacy reporting directives, and the last call decides where the reports go. The choice is the host's: a plugin that sets the destination after the panel did fails the boot.

## Roll out a stricter policy

This configuration tests the default policy without the CDN exception. `content_security_policy_report_only()` asks the browser to report violations without blocking content under this policy.

::include[../../../rust/examples/shop/docs/deployment/src/csp.rs#deployment/csp/5]{meta='title="src/admin/mod.rs"'}

Exercise each workflow, including custom components. Fix missing nonces and add the origins you intend to trust. Then remove `content_security_policy_report_only()`, keep reporting enabled and test again under enforcement.

## Troubleshooting

Check `img-src` for missing images and the nonce for missing runtime styles. Use `FrameAncestors` for the site embedding your panel. Check every policy sent by a proxy or CDN too. Each enforced policy must permit the operation.

## See also

- Reference: [Production checklist](checklist.md)
- Testing: [Test events and collaboration](../testing/events-and-notifications.md)
- Explanation: [Security boundaries and responsibilities](../concepts/security.md)
