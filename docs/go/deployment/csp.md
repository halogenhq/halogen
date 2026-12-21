---
title: Configure Content Security Policy
description: Allow required content sources and collect policy reports before enforcement.
type: how-to
related:
  - deployment/index
  - getting-started/how-it-works
prerequisites:
  - getting-started/how-it-works
---

Configure the sources your content needs through the panel's Content Security Policy. The first middleware of the [panel's own stack](../../getting-started/how-it-works.md#routes-and-the-panel-stack) sends the policy with a fresh nonce on every response that the stack handles.

## Allow the sources your content needs

`Panel.ContentSecurityPolicy` takes a directive and the sources to allow in it, beside the panel's own. Supply each source as its own string, nonempty and without whitespace, semicolons or commas:

::include[../../../go/examples/shop/docs/deployment/csp/admin/panel.go#deployment/csp/1]{meta='title="admin/panel.go"'}

Each call adds to the calls before it, so call it once per directive. A plugin's sources join yours, and neither can remove the other's.

| Directive | CSP directive | Content |
|---|---|---|
| `DirectiveScriptSrc` | `script-src` | Script sources; browsers supporting `'strict-dynamic'` ignore host allow-lists here. |
| `DirectiveStyleSrc` | `style-src` and `style-src-elem` | External stylesheets. |
| `DirectiveImgSrc` | `img-src` | Images and avatars. |
| `DirectiveFontSrc` | `font-src` | Font files. |
| `DirectiveConnectSrc` | `connect-src` | Fetches and connections from custom components. |
| `DirectiveMediaSrc` | `media-src` | Audio and video. |
| `DirectiveFrameSrc` | `frame-src` | Embedded pages. |
| `DirectiveWorkerSrc` | `worker-src` | Web workers. |
| `DirectiveFrameAncestors` | `frame-ancestors` | Origins allowed to embed the panel. |

The panel's `Register` refuses a malformed source, `'unsafe-eval'`, `'unsafe-inline'`, `'unsafe-hashes'` or `*` in `script-src`, and `'unsafe-inline'` in `style-src`, so the application doesn't start. Adding `'unsafe-eval'` to the scripts reports:

```text
halogen: the admin panel's Content Security Policy: its script-src: the panel's scripts run only its own, so it can't allow 'unsafe-eval'
```

## Inspect the default policy

The panel uses a request nonce and strict dynamic script loading. Asset modules inherit trust from their loading script. Form expressions run through an interpreter. Rich-editor block previews execute neither scripts nor inline handlers.

Stylesheets default to the same origin; runtime style elements need the nonce. Style attributes remain allowed for geometry. The policy limits objects, base URLs, forms and framing. `Broadcasting` adds the Reverb server's origin to connections. Laravel Go's error pages receive the nonce too.

```text
default-src 'self'; script-src 'nonce-…' 'strict-dynamic'; style-src 'self' 'nonce-…';
style-src-elem 'self' 'nonce-…'; style-src-attr 'unsafe-inline'; img-src 'self' data: blob:;
font-src 'self'; connect-src 'self'; object-src 'none'; base-uri 'none'; form-action 'self';
frame-ancestors 'self'
```

## Give your own code the nonce

Your code that runs inside the panel's stack, such as a custom page's `Props` and handlers, an action's handler and a render hook's `PropsFunc`, receives a context that carries the request's nonce: `vite.CSPNonce(ctx)` returns it. Browser code reads the nonce from the root view's meta element before inserting runtime styles. Without it, the default policy blocks the style element.

```tsx {title="resources/js/components/stock-chart.tsx"}
const nonce = document.querySelector<HTMLMetaElement>('meta[property="csp-nonce"]')?.nonce;

const style = document.createElement('style');
if (nonce) style.nonce = nonce;
style.textContent = '.stock-chart { min-height: 12rem; }';
document.head.append(style);
```

## Collect violation reports

`ContentSecurityPolicyReportToPanel` accepts reports at the panel's `POST {panel}/csp-reports` without a session or CSRF token. It allows 60 requests per minute per network, an IPv4 address or an IPv6 `/64`, and 64 KiB bodies, logs at most 20 violations per request at the warning level and reads both the Reporting API's and `report-uri`'s formats. A body in neither format gets `400`.

::include[../../../go/examples/shop/docs/deployment/csp/reports/panel.go#deployment/csp/4]{meta='title="admin/panel.go"'}

Logs omit query strings, fragments and blocked-code samples but retain paths. Restrict access to the logs and keep secrets out of paths.

`ContentSecurityPolicyReportTo(url)` selects an external collector instead. Both add `report-uri` and `report-to` to the policy and send the `Reporting-Endpoints` header, and the last call decides where the reports go. The choice is the host's: a plugin that sets the destination after the panel did stops the boot.

## Roll out a stricter policy

Use `ContentSecurityPolicyReportOnly` while exercising every affected workflow: the panel sends the policy as `Content-Security-Policy-Report-Only`, so browsers report what it would refuse and refuse nothing.

::include[../../../go/examples/shop/docs/deployment/csp/rollout/panel.go#deployment/csp/5]{meta='title="admin/panel.go"'}

Inspect missing nonces and required origins and correct them. Then remove `ContentSecurityPolicyReportOnly` to enforce the policy, keep the reports enabled and test custom components again.

## Troubleshooting

For blocked images, inspect `img-src` reports and allow the intended origin. Give runtime styles the nonce. Add an embedding origin through `DirectiveFrameAncestors` where intended. A proxy's independent policy must also allow connections; one permissive header cannot relax another enforced header.

## See also

- Explanation: [Declarations, the schema and the renderer](../../getting-started/how-it-works.md#schema-and-renderers)
- Reference: [Asset modules, manifests and loading](../../shared/element-contract.md#asset-module-contract)
- How-to: [Draw custom fields, columns, entries and hook content](../../extending/custom-components.md#draw)
