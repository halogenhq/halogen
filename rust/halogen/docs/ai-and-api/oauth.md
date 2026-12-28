# OAuth

Let users connect an AI app or another client to your panel by logging in and choosing what it may do.

## Introduction

With OAuth, a user connects an app to your panel in their browser. The app sends them to your panel, where they log in and choose what it may do. The app then receives a token, and the user has nothing to copy. AI apps such as Claude connect this way:

```rs title="src/admin/mod.rs"
.oauth::<OauthClient>()
.mcp(Mcp::new())
.api(Api::new())
```

You add the panel's `oauth` method, and Halogen provides the rest: the page that asks the user, the tokens and their renewal. The panel must also have an [MCP server](mcp-server.md) or an [HTTP API](http-api.md) to connect to. Without one, it doesn't start.

For a script that runs without a person, an [access token](access-tokens.md) is easier. You may offer both.

## Setting up the tables

If you already added [access tokens](access-tokens.md), you have the tables. If not, this command writes them:

```sh
laravel halogen:install --ai
```

Run `laravel migrate`, then pass the client model to the panel's `oauth` method:

```rs title="src/models/oauth_client.rs"
use laravel::db::Json;
use laravel::model::model;
use laravel::str::Ulid;
use laravel::time::Timestamp;

/// An AI client that staff connect to the shop's MCP server, such as Claude, known by its
/// metadata document or registered, which holds the store of the panel's OAuth server.
#[model(table = "halogen_oauth_clients")]
#[derive(halogen::OauthStore)]
pub struct OauthClient {
    pub id: Ulid,
    pub client_id: String,
    pub name: String,
    pub client_uri: Option<String>,
    pub logo_uri: Option<String>,
    pub redirect_uris: Json<Vec<String>>,
    pub is_registered: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
```

The tables hold the apps, what each user allowed, the codes, the tokens and the accounts linked by an [identity provider](#enterprise). Codes and tokens are stored as hashes.

Your user model must implement `laravel::auth::MustVerifyEmail`. If your models have other names, set them with the `user`, `consents`, `codes`, `tokens` and `identities` arguments of `#[oauth]`.

## What the user sees

The user logs in to the panel as usual. A page then names the app, shows its address and asks what to allow. If the app names its home page at that address, the address links to it. The user may:

- take away some of what the app asks for, such as writing
- limit it to some resources
- limit it to some tenants, in a panel that has them

The page lists only the scopes that this user [may use](access-tokens.md#choosing-what-a-token-may-do).

If they choose **Allow**, the app gets access. The panel first asks them to [confirm who they are](../users/profile.md#what-counts-as-a-confirmation), unless they did so recently. An admin who is [signed in as a colleague](../users/impersonation.md) can't allow an app, and gets a `403`.

The page asks again if the app wants more later. The new answer works like this:

- If it leaves out a tenant the app had, the app loses that tenant.
- If it leaves out a scope, the app keeps the scope. If the answer also adds a tenant, the app loses the scope instead.
- When the app loses a tenant or a scope, the tokens it had before stop working.

To take away a scope, the user chooses **Revoke** and connects the app again.

Each app appears under **Connected apps** on the user's [profile page](access-tokens.md#let-users-create-tokens), with its address. An app that registered itself may have several, and the list shows them all. **Revoke** disconnects the app from the panel's MCP server and HTTP API at once.

If several panels share the tables, each one lists and disconnects its own apps. A [password reset](../users/password-reset.md#access-tokens-and-connected-apps) disconnects every app in all of them.

The user allows the MCP server and the HTTP API separately. An app connected to the first can't use the second until the user allows that too.

To do the same in code, use `Oauth::<User>::of::<OauthClient>()`. Its `connected_clients` method lists the apps of a user in every panel that shares the tables, and `revoke_client` disconnects one from all of them.

## Accepting apps that register themselves

Your panel must know an app before a user can connect it. Most apps publish a page about themselves and use its address as their name. Your panel reads that page, so you have nothing to do.

Some older apps have no such page, and ask to register with your panel instead. This is off by default. To turn it on, use the `dynamic_client_registration` method:

```rs title="src/admin/mod.rs"
pub fn panel(panel: Panel<User>) -> Panel<User> {
    panel.oauth::<OauthClient>().dynamic_client_registration()
}
```

:::warning
Anyone on the internet can then register an app under any name. A user must still allow it, so ask your team to check the address on the page before they do.
:::

Turn it on only if an app you need can't connect without it.

## Writing your own client

You need this section only if you write an app that connects to the panel.

### Describing your app

Publish a JSON document about your app on a public HTTPS address, and use that address as the `client_id`:

```json {title="https://app.example.com/oauth/client.json"}
{
  "client_id": "https://app.example.com/oauth/client.json",
  "client_name": "Warehouse",
  "client_uri": "https://app.example.com",
  "redirect_uris": ["https://app.example.com/callback"],
  "token_endpoint_auth_method": "none"
}
```

The `client_uri` is your app's home page, and you may leave it out. The user gets a link to it if it's on the same host as the `client_id`.

The document must follow these rules:

- The `client_id` inside is the same address.
- It is 5 KiB at most, and answers within five seconds without a redirect.
- It holds no secret.
- It lists one to ten `redirect_uris`, without a `#` part. Each needs HTTPS, except for an address on the user's own computer, such as `http://127.0.0.1:3000/callback`.

The panel reads the document again after one hour, or after the time its cache headers give, between five minutes and a day. If your address doesn't answer then, the panel uses its last copy for one more day.

If the panel accepts registration, you may send the same `redirect_uris` to `POST /admin/oauth/register` instead.

### Asking the user

Your app can find every address by itself. A request without a token gets a `401`, whose `WWW-Authenticate` header has the address of a description in `resource_metadata`. That description leads to the panel's own, at `/.well-known/oauth-authorization-server/admin`. Many OAuth libraries follow them for you. If your panel is behind a proxy, make sure that it keeps this header.

Then take these steps:

1. Send the browser to `/admin/oauth/authorize` with `response_type=code`, your `client_id`, a `redirect_uri` from your list, the `scope`, a `state`, the `resource` and a PKCE challenge that uses `S256`.
2. The user allows the app within ten minutes. The browser returns to your address with a `code`. Check that the `state` is the one you sent, and that `iss` is the panel's address, such as `https://shop.example.com/admin`.
3. Send the code to `POST /admin/oauth/token` within five minutes, with the values below. Each code works once, and a request with a wrong value uses it up too.

```text
grant_type=authorization_code
code=the code
client_id=the same as before
redirect_uri=the same as before
resource=the same as before
code_verifier=your PKCE verifier
```

The `resource` is the full address of the server you want, such as `https://shop.example.com/admin/mcp`. For any other address, you get the error `invalid_target`. The [scopes](access-tokens.md#choosing-what-a-token-may-do) are those of an access token, so `read:orders` asks to read orders only.

In a panel with tenants, use a tenant's address, such as `https://shop.example.com/admin/north-shop/api`. For the MCP server, you may also ask for `/admin/mcp`. That token works at the address of each tenant the user allowed.

### Renewing and ending access

An access token works for one hour. It comes with a refresh token that lasts 30 days. To get another pair, send the refresh token to the same address with `grant_type=refresh_token`. You may ask for fewer scopes, but not for more or for another `resource`. Each refresh token works once, so save the pair you receive before you use it.

:::warning
If your app sends an old refresh token again, the panel treats it as stolen. It revokes every token this user gave your app, and they must connect again.
:::

To end access yourself, send a token to `POST /admin/oauth/revoke`.

The token and revoke addresses each accept 60 requests per minute from one network, and registration accepts 10. The token address also accepts 60 per minute from one app. After a `429`, wait for the seconds in `Retry-After`.

## Connecting apps for a whole company

If your company uses an identity provider, it can allow an AI app for everyone at once. Your team then doesn't see the page that asks. This works for the MCP server only, and the provider and the app must both support it.

Turn it on in your `.env` file. `APP_URL` must be the panel's public address, because the provider's tokens name it:

```ini {title=".env"}
HALOGEN_MCP_IDP_ISSUER=https://login.example.com
HALOGEN_MCP_IDP_JWKS_URI=https://login.example.com/.well-known/jwks.json
HALOGEN_MCP_IDP_TENANT=acme
```

| Setting | Holds |
|---|---|
| `HALOGEN_MCP_IDP_ISSUER` | The address of your provider. It turns the feature on. |
| `HALOGEN_MCP_IDP_JWKS_URI` | The address of the provider's public keys. Required, and it must use HTTPS. |
| `HALOGEN_MCP_IDP_TENANT` | Your company's name at the provider. |
| `HALOGEN_MCP_IDP_ALGORITHMS` | The signatures you accept, separated by commas. The default is `RS256,ES256`. |

:::warning
If your provider serves many companies from one address, set the tenant. Without it, the panel accepts the users of all of them.
:::

To set these values in code, change the `halogen::ai::oauth::enterprise::EnterpriseAuthorization` section of your application's configuration.

The first time, the panel looks for a user with the same email address. The address must be verified on both sides. After that, the panel recognizes the person by the provider, the company and the ID they have there, even if their address changes.

Such an app can only read unless the provider allows more. If the provider later allows less, a token the app already has keeps its scopes until it ends, within the hour. **Revoke** on the profile page stops it at once. To disconnect the app for good, revoke it both in the panel and at the provider, or the provider will let it in again.

### Checking the provider's token

If you set up the provider's side, its tokens must pass the checks below. The app sends the provider's token as `assertion` to `POST /admin/oauth/token`, with its `client_id` and `grant_type=urn:ietf:params:oauth:grant-type:jwt-bearer`. The panel checks these rules:

- The type is `oauth-id-jag+jwt`, and the issuer and the tenant are the ones you set.
- The only audience is the panel, such as `https://shop.example.com/admin`, and the `client_id` is the app's.
- If it has a `resource`, it names the panel's MCP server, such as `https://shop.example.com/admin/mcp`.
- It has a `jti` that was never used before. If your application runs on several servers, they must share a cache to check this.
- It has a `sub`, an `iat` and an `exp` that is within an hour. If it has an `nbf`, that time must have come. The panel accepts clocks that differ by up to 60 seconds.
- If it has a `scope`, at least one of its scopes is one the panel knows. The others are ignored.
- `email_verified` is true the first time.

The addresses of the panel and its MCP server start with the scheme, host and port of `APP_URL`, even if your application answers on other addresses too. If the panel has a domain of its own, it takes the place of the host. Leave out a default port. A path in `APP_URL` is ignored.

The app gets a token for one hour and no refresh token. It asks the provider again when it needs another one.

## Available methods

| Option | Method | Does |
|---|---|---|
| OAuth | `Panel::oauth` | Lets users connect apps, and sets where they are kept. |
| Connected apps | `Oauth::of`, `connected_clients`, `revoke_client` | Lists and disconnects the apps of a user in code. |
| Registration | `Panel::dynamic_client_registration` | Lets apps register themselves. Off by default. |
| Company login | `EnterpriseAuthorization` | Connects apps for everyone at a company. |
