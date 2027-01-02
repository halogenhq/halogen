---
title: Security
description: Learn what the panel protects for you, what you decide yourself and how to set the content security policy.
---

## Introduction

Halogen checks every request on the server, whatever the browser shows. A hidden button or a disabled field is never the only protection.

Your part is to say who may do what, in three decisions:

1. Your panel's rule decides who may enter.
2. The resource's query decides which records they can reach.
3. The policy decides what they may do with each record, and field rules decide which values they see.

In Shop, the staff may read the products, but only admins see what they cost.

## Deciding who may enter

The installer writes a rule for local work. Before you deploy, replace it with [a rule of your own](../users/index.md), such as "staff and admins". A customer of your store can then log in to the store but not to the panel.

You may also ask for a verified email address or a [second factor](../users/multi-factor-authentication.md).

### Allowing only your own network [#network]

Some companies want the panel to open only from their office or their VPN. Write a middleware that looks at the address of each request:

::include[../../rust/examples/shop/docs/test-and-deploy/src/security.rs#production/security/network-middleware]{meta='title="src/http/middleware/only_from_the_shop.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/security/network/network.go#production/security/network-middleware]{meta='title="network/network.go"'}

::include[../../php/examples/shop/docs/app/Security/OnlyFromTheShop.php#production/security/network-middleware]{meta='title="app/Http/Middleware/OnlyFromTheShop.php"'}

Then add it to the panel:

::include[../../rust/examples/shop/docs/test-and-deploy/src/security.rs#production/security/network]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/security/network/admin/panel.go#production/security/network]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Security/Snippets.php#production/security/network]{meta='title="app/Providers/AdminPanelProvider.php"'}

Anyone elsewhere gets a `403` response, on the login page too. If they leave the office while logged in, their next click gets the same.

Behind a load balancer, [tell Laravel which proxies you trust](deployment.md#trusting-your-proxy-and-hosts). Otherwise every request seems to come from the load balancer.

:::warning
The panel's middleware doesn't run for the [HTTP API](../ai-and-api/http-api.md) or the [MCP server](../ai-and-api/mcp-server.md). If you use one of them, set the same rule in your proxy or firewall.
:::

### Asking for a login in front of the panel [#proxy-login]

A service such as Cloudflare Access or Google's Identity-Aware Proxy may ask for a login before a request reaches your application. The panel needs no setting for it. Once that login ends, the panel loads the page again, and the service shows its own login. A user with unsaved changes sees a message instead, which opens the login in a new tab, and saves once they return.

Cloudflare's challenge, which checks the browser, works in the same way.

## Limiting records and actions

Each resource has a [policy](../users/policies.md). A page may be old by the time somebody submits it, so Halogen checks the policy again when the request arrives.

A record outside the resource's query answers `404`, as if it didn't exist. If you write your own queries, for a widget or a search, limit them in the same way.

On a panel with [tenants](../users/tenancy.md), Halogen limits each resource to the current tenant and sets the owner of each record it creates. If you turn this off :rust[with `without_tenant_scope`]:go[with `WithoutTenantScope`]:php[by returning `false` from `isScopedToTenant`], your own query must do it.

Write a test for [what each role is refused](../testing/resources.md#testing-permissions), and check that a refused request changed nothing.

## Hiding values

Anyone who opens a page can read everything it receives, even if no column shows it. To hide a cost from the staff, use [field authorization](../users/authorization.md), which leaves the value out of the response. Hiding the column isn't enough.

Check the other places where a value can appear: an [export](../resources/exporting.md), the label of a select option and the data you give a [custom component](../customization/custom-components.md).

### Sending whole records

By default, a page receives the values of the columns, fields and entries it shows. It also receives the record's key and the attribute you use as its title, even if no column shows them.

:::rust
You may send every column of the record instead with an option of the resource's attribute, as in `#[halogen::resource(model = Order, without_projection)]`. Do this only if the user may read all of them.

The option also reaches the [HTTP API](../ai-and-api/http-api.md) and the [MCP server](../ai-and-api/mcp-server.md). They then send whole records too, without the fields that you [keep from them](../ai-and-api/resource-access.md).
:::

:::go
You may send every column of the record instead by calling `WithoutProjection` on the resource. Do this only if the user may read all of them.

The method also reaches the [HTTP API](../ai-and-api/http-api.md) and the [MCP server](../ai-and-api/mcp-server.md). They then send whole records too, without the fields that you [keep from them](../ai-and-api/resource-access.md).
:::

:::php
A page never sends the other columns, so a closure that formats a value may read the whole record on the server. A [custom page](../panels/custom-pages.md) sends what you return from `props`. Pass the values one by one there, and never a whole model.
:::

### Protecting the browser's history

The browser keeps the pages you visited so that the back button works. Halogen encrypts them, so nobody can read them on a shared computer after you log out. This needs HTTPS.

You may turn it off using :rust[`without_history_encryption`]:go[`WithoutHistoryEncryption`]:php[`withoutHistoryEncryption`]. The [health checks](health-checks.md) then remind you of it.

### Keeping files private

Keep exports, failed imports, the files that actions make and uploads that wait for a save on [a private disk](queues-and-files.md#files). Anyone who has the address of a public file can open it without logging in.

By default, the panel uses your application's default disk, and you may choose another with :rust[`files_disk`]:go[`FilesDisk`]:php[`filesDisk`]. :rust[If that disk is public, the panel doesn't start. You may skip this check using `allow_public_files_disk`, but only for a disk whose addresses nobody can guess or list.]:go[If that disk is public, the panel doesn't start. You may skip this check using `AllowPublicFilesDisk`, but only for a disk whose addresses nobody can guess or list.]:php[If that disk is public, `php artisan optimize` fails, and the panel refuses to write its files there. You may skip this check using `allowPublicFilesDisk`, but only for a disk whose addresses nobody can guess or list.]

A user may also upload files that they never save. To limit how many bytes each user has waiting, use :rust[`max_pending_upload_bytes`]:go[`MaxPendingUploadBytes`]:php[`maxPendingUploadBytes`].

## Trusting submitted values

Somebody can change a hidden field, a selected key or a price before they send a form. Halogen checks each value against the field's rules and the options the user may choose. In your own actions and hooks, do the same, and set the owner of a record yourself.

A bulk action reads [1,000 selected records](../tables/sorting-and-pagination.md#limiting-bulk-selection) at most, unless you change the limit.

:::php
The panel sends its forms as JSON, which PHP reads whole. If a script of yours sends an ordinary form with more fields than `max_input_vars` allows, PHP drops the rest without an error. The panel then answers `413`, so that no save loses data.
:::

If two people edit one record, the second save [shows what changed](../resources/editing-records.md#stale-saves) instead of overwriting it. You lose this protection if you turn it off :rust[with `without_version_check`]:go[with `WithoutVersionCheck`]:php[by returning `false` from `hasVersionCheck`]. For a rule that must always hold, such as a unique number, add a constraint to the database as well.

## Limiting access tokens

An [access token](../ai-and-api/access-tokens.md) works only in the panel that created it. Any other panel answers `401`, even if both have the same users.

A token reaches every tenant its owner belongs to, including those they join later. To limit it to some, use :rust[`only_tenants`]:go[`OnlyTenants`]:php[`onlyTenants`] when you create the token. Another tenant then answers `404`. On the MCP server, the address without a tenant answers `403`.

The token remembers the tenant itself, not its address. If another store takes over the address of a deleted one, the token doesn't work there.

A token without a panel doesn't work:rust[, such as one from [before 0.5](../ai-and-api/access-tokens.md#token-panel)]:go[, such as one from [before 0.5](../ai-and-api/access-tokens.md#token-panel)].

## Limiting the assistant

The [assistant](../ai-and-api/assistant.md) sends your team's questions, the page they share and the records it reads to an AI provider. It reads only the [resources you open](../ai-and-api/resource-access.md), and there only what the user may read. A page of any other resource shares nothing with it.

:rust[By default, everyone uses the provider in your environment. To choose one in code, use `provider` for the whole panel.]:go[By default, everyone uses the provider in your environment. To choose one in code, use `Provider` for the whole panel.]:php[Everyone uses the provider that you name with `provider`.] If each tenant has a key of its own, use :rust[`provider_with`]:go[`ProviderFunc`]:php[`providerUsing`], which [chooses for each user](../ai-and-api/assistant.md#choosing-a-provider-for-each-user).

To keep a field from every AI client, such as private notes on an order, use :rust[`without_fields`]:go[`WithoutFields`]:php[`withoutFields`] in the [resource's access](../ai-and-api/resource-access.md).

The assistant asks before it changes anything. An approval counts for one change, with the values the user saw. Halogen checks the permission and the record again before it writes. If the same approval arrives twice, one of them gets a `409`.

## Content security policy [#csp]

A content security policy tells the browser which scripts, styles and images a page may load. If somebody manages to add a script to a page, the browser refuses to run it.

The panel sends a strict policy with every page. By default, it allows:

- Scripts that carry the page's nonce, and the scripts that those load. A nonce is a random value that changes with each page.
- Stylesheets from your own domain, and `<style>` elements with the nonce. An inline `style` attribute is allowed too.
- Images from your own domain, and `data:` and `blob:` images, which previews use.
- Audio, video and frames from your own domain, which the [file viewer](../infolists/file-entry.md#opening-a-file) uses.
- Fonts from your own domain.
- Requests to your own domain and to [Reverb](../panels/realtime.md), if you use it.
- Forms that submit to your own domain, and frames that show your panel on it.

It refuses `<object>`, `<embed>` and `<base>` elements.

:::php
If you serve your assets from another address with `ASSET_URL`, the policy allows it for stylesheets, fonts and images.

While `APP_DEBUG` is on, an error shows Laravel's own page, whose script and style have no nonce. The panel sends that page without a policy. In the `local` environment, it may also open in a window over the page you are on, so the panel's other pages only report what they would refuse. Your browser's console lists it. Check the console before you deploy, since your server refuses what your own computer lets through.
:::

### Allowing another address

If your images come from a CDN, the browser refuses them until you allow its address. Use the :rust[`content_security_policy`]:go[`ContentSecurityPolicy`]:php[`contentSecurityPolicy`] method:

::include[../../rust/examples/shop/docs/test-and-deploy/src/security.rs#test-and-deploy/security/csp-1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/security/admin/panel.go#test-and-deploy/security/csp-1]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Security/AdminPanelProvider.php#test-and-deploy/security/csp-1]{meta='title="app/Providers/AdminPanelProvider.php"'}

Each call adds to the ones before it. You may allow addresses for these kinds of content:

| To allow | Rust | Go | PHP |
|---|---|---|---|
| Images | `Directive::ImgSrc` | `DirectiveImgSrc` | `Directive::ImgSrc` |
| Fonts | `Directive::FontSrc` | `DirectiveFontSrc` | `Directive::FontSrc` |
| Stylesheets | `Directive::StyleSrc` | `DirectiveStyleSrc` | `Directive::StyleSrc` |
| Scripts | `Directive::ScriptSrc` | `DirectiveScriptSrc` | `Directive::ScriptSrc` |
| Requests from your components | `Directive::ConnectSrc` | `DirectiveConnectSrc` | `Directive::ConnectSrc` |
| Audio and video | `Directive::MediaSrc` | `DirectiveMediaSrc` | `Directive::MediaSrc` |
| Pages inside a frame, such as a video player | `Directive::FrameSrc` | `DirectiveFrameSrc` | `Directive::FrameSrc` |
| Web workers | `Directive::WorkerSrc` | `DirectiveWorkerSrc` | `Directive::WorkerSrc` |
| Other sites that may show your panel in a frame | `Directive::FrameAncestors` | `DirectiveFrameAncestors` | `Directive::FrameAncestors` |

You don't need an entry for your own [components](../customization/custom-components.md). Most browsers ignore the address of a script. They run the scripts the panel loads, and those that these scripts load in turn.

:::php
A [plugin](../plugins/index.md) may allow an address too, such as that of its map's tiles. Only your application may let other sites show the panel in a frame.
:::

The panel won't start if you weaken the two strictest rules. For scripts, it refuses `*`, `'unsafe-inline'`, `'unsafe-eval'` and `'unsafe-hashes'`. For stylesheets, it refuses `'unsafe-inline'`.

### Allowing the files of a disk

If you keep files in a bucket, such as one on S3, the browser loads them from the bucket's address. Name the disk with the :rust[`content_security_policy_disk`]:go[`ContentSecurityPolicyDisk`]:php[`contentSecurityPolicyDisk`] method, and your panel may show the disk's images, audio and video:

::include[../../rust/examples/shop/docs/test-and-deploy/src/security.rs#production/security/disk]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/security/disk/panel.go#production/security/disk]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Security/Snippets.php#production/security/disk]{meta='title="app/Providers/AdminPanelProvider.php"'}

The policy allows the address of the disk's public URLs and the one that signs its private files. They follow the disk's configuration, so a bucket in staging needs no other code. If a disk reads through to another one, the files of both may show.

You don't need this for a local disk, since your application serves its files.

:::go
Laravel adds the `s3` disk only where `AWS_BUCKET` is set. Without it, the panel still starts, and logs a warning that the disk is missing. Set `AWS_DEFAULT_REGION` too, because the address of an S3 disk's private files holds its region.
:::

### Adding a script or style of your own

The browser runs an inline script or style only if it carries the page's nonce. :rust[In your middleware]:go[In your middleware]:php[In your middleware or a Blade view], read it with :rust[`laravel::view::csp_nonce()`]:go[`vite.CSPNonce(ctx)`]:php[`Vite::cspNonce()`].

In the browser, copy it from the page before you add a style:

```js
const style = document.createElement("style");
style.nonce = document.querySelector('meta[property="csp-nonce"]').nonce;
```

### Seeing what was refused

The browser can report each refusal to you. To write the reports to your application's log, use :rust[`content_security_policy_report_to_panel`]:go[`ContentSecurityPolicyReportToPanel`]:php[`contentSecurityPolicyReportToPanel`]:

::include[../../rust/examples/shop/docs/test-and-deploy/src/security.rs#test-and-deploy/security/csp-4]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/security/reports/panel.go#test-and-deploy/security/csp-4]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Security/Snippets.php#test-and-deploy/security/csp-4]{meta='title="app/Providers/AdminPanelProvider.php"'}

Each line names the page, the address that was refused and where it was used. It leaves out the page's query.

The browser sends the reports to `POST /admin/csp-reports`, in the `report-uri` or the `report-to` format. This address needs no login, so the panel limits what it takes. One network may send 60 requests a minute, of 64 KB each, and the panel logs at most 20 refusals from each request.

If you use a reporting service, send the reports to its address with :rust[`content_security_policy_report_to`]:go[`ContentSecurityPolicyReportTo`]:php[`contentSecurityPolicyReportTo`]:

::include[../../rust/examples/shop/docs/test-and-deploy/src/security.rs#production/security/report-to]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/security/collector/panel.go#production/security/report-to]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Security/Snippets.php#production/security/report-to]{meta='title="app/Providers/AdminPanelProvider.php"'}

Reports go to one place, so the last of the two calls wins.

### Trying a policy first

If you aren't sure what your pages load, you may collect reports without refusing anything. Use :rust[`content_security_policy_report_only`]:go[`ContentSecurityPolicyReportOnly`]:php[`contentSecurityPolicyReportOnly`]:

::include[../../rust/examples/shop/docs/test-and-deploy/src/security.rs#test-and-deploy/security/csp-5]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/security/rollout/panel.go#test-and-deploy/security/csp-5]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Security/Snippets.php#test-and-deploy/security/csp-5]{meta='title="app/Providers/AdminPanelProvider.php"'}

Open the pages your team uses, and try your own components and uploads. Then go through the log:

- Allow an address only if you recognize it and your panel needs it. Anyone can send a report, so the log may name addresses that your pages never use.
- If your own inline script or style was refused, give it [the nonce](#adding-a-script-or-style-of-your-own).

When the log stays quiet, remove the call, since the policy protects nobody until you do. You may keep the reports on to hear of later refusals.

If your proxy sends a policy as well, the browser follows both. Allow the address in each of them.

## Answering a company's questions [#questionnaire]

Before a company lets its staff use your panel, it may send you a list of questions about security. These are the common ones, with what Halogen does and where to read more:

| Question | Answer |
|---|---|
| Can we log in with our company's accounts? | Yes, with a provider that speaks [OpenID Connect](../users/company-login.md), such as Microsoft Entra ID, Okta, Keycloak or Google Workspace. |
| Can we turn off passwords? | Yes. The [login page](../users/login.md#logging-in-without-a-password) then only shows your provider's button. |
| Do our groups decide who may do what? | Yes, if your provider sends them. You [read the groups at each login](../users/company-login.md#giving-each-group-a-role) and save a role. |
| Do you support SAML or SCIM? | [Neither](#saml-and-scim). |
| Can you require a second factor? | Yes, for [everyone or for some users](../users/multi-factor-authentication.md#requiring-a-second-factor): an authenticator app, a code by email or a passkey. |
| Who may see and change what? | You write [policies](../users/policies.md) in code. With the [Permissions plugin](https://halogenhq.dev/plugins/permissions), an admin edits the roles in the panel. |
| Can we limit it to our network? | Yes, with a [middleware](#network). |
| Are guessed passwords slowed down? | Yes. By default, one network may fail [five times a minute](../users/login.md#limit-failed-logins). |
| Does a login end when nobody is there? | Yes, after the [time you choose](../users/login.md#idle-timeout). |
| Can a user log out a lost device? | Yes, from [their profile](../users/profile.md#devices), with their password. For a user without one, [you end the session](../users/company-login.md#removing-someone). |
| Is there an audit log? | Yes, once you turn on the [activity log](../resources/activity-log.md). It keeps who changed what, when, and the values before and after. While an admin [acts as a colleague](../users/impersonation.md), a change is in the colleague's name, and the log also shows when that started and stopped. |
| Can we export the log, and how long do you keep it? | It [exports to CSV](../resources/activity-log.md#exporting-the-entries). You choose [how long it stays](../resources/activity-log.md#deleting-old-entries). By default, it stays forever. |
| Can you send events to our monitoring? | Yes. Listen to the [security events](../reference/events.md#security-events) and the [write events](../reference/events.md#write-events), and pass them on. |
| Is our data apart from that of other customers? | With tenants, each customer only reaches its own records. They [share one database](../users/tenancy.md). |
| How is access by scripts and AI limited? | An [access token](../ai-and-api/access-tokens.md#choosing-what-a-token-may-do) has scopes and an end date, and never more rights than its owner. |
| What personal data do you store? | The [list](personal-data.md#what-the-panel-stores) says what, where and for how long. |
| Do you make backups? | That is up to you. [Backing up](deployment.md#backing-up) says what a backup needs, and the [Backup plugin](https://halogenhq.dev/plugins/backup) shows yours in the panel. |
| Has somebody from outside tested it? | No. [Project status](../prologue/project-status.md#what-the-security-reviews-found) lists what the project's own reviews found. |
| How do we report a hole? | [Privately on GitHub](../prologue/support-policy.md#security-policy). You get an answer within 7 days. |
| Is it accessible? | It aims for WCAG 2.2 at level AA. [Nobody outside the project has audited it](../prologue/support-policy.md#accessibility). |

Where your answer depends on your own code, such as a policy or a listener, check it before you send it.

### SAML and SCIM [#saml-and-scim]

Halogen has neither.

If your customer's provider only speaks SAML, put a broker between the two. It speaks SAML to your customer and OpenID Connect to your panel. Keycloak can do this, and then you set it up as on the page about [company login](../users/company-login.md). You may also write the login yourself, on [a page of your application](../users/login.md#using-your-applications-login-page).

With SCIM, a company adds and removes users in your application as its staff changes. Without it, the code on the page about [company login](../users/company-login.md#giving-each-group-a-role) adds a user at their first login and updates their role at each one. Someone who leaves can't log in again, but a login that is still open stays until it ends. [Removing someone](../users/company-login.md#removing-someone) shows how to end it at once.

## Available methods

These methods go on the panel:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Network | `middleware` | `Middleware` | `middleware` | Run your own check on every request to the panel. |
| Address | `content_security_policy` | `ContentSecurityPolicy` | `contentSecurityPolicy` | Allow content from another address. |
| Disk | `content_security_policy_disk` | `ContentSecurityPolicyDisk` | `contentSecurityPolicyDisk` | Show the images, audio and video of a disk with an address of its own. |
| Reports in your log | `content_security_policy_report_to_panel` | `ContentSecurityPolicyReportToPanel` | `contentSecurityPolicyReportToPanel` | Log what the browser refused. |
| Reports elsewhere | `content_security_policy_report_to` | `ContentSecurityPolicyReportTo` | `contentSecurityPolicyReportTo` | Send the reports to a service. |
| Trial | `content_security_policy_report_only` | `ContentSecurityPolicyReportOnly` | `contentSecurityPolicyReportOnly` | Report without refusing. |
| History | `without_history_encryption` | `WithoutHistoryEncryption` | `withoutHistoryEncryption` | Keep the browser's history unencrypted. |
| Files disk | `files_disk` | `FilesDisk` | `filesDisk` | Choose where the panel keeps its own files. |
| Public disk | `allow_public_files_disk` | `AllowPublicFilesDisk` | `allowPublicFilesDisk` | Let the panel's own files be on a public disk. |
| Waiting uploads | `max_pending_upload_bytes` | `MaxPendingUploadBytes` | `maxPendingUploadBytes` | Limit what each user has waiting to be saved. |

These go on a resource, the assistant, a token's grant and a resource's AI access:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| All tenants | `without_tenant_scope` | `WithoutTenantScope` | `isScopedToTenant` | Don't limit a resource to the current tenant. |
| Whole records | `without_projection` | `WithoutProjection` | | Send every column of a record. |
| Overwriting | `without_version_check` | `WithoutVersionCheck` | `hasVersionCheck` | Let the last save win. |
| Provider | `provider`, `provider_with` | `Provider`, `ProviderFunc` | `provider`, `providerUsing` | Choose the assistant's AI provider for everyone or for each user. |
| Tenants of a token | `only_tenants` | `OnlyTenants` | `onlyTenants` | Limit a token to some tenants. |
| Fields kept from AI | `without_fields` | `WithoutFields` | `withoutFields` | Hide fields from every AI client. |
