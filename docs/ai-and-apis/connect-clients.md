---
title: Connect Claude, ChatGPT and VS Code
description: Connect Claude, Claude Code, ChatGPT and VS Code to a panel's MCP server, with OAuth or a personal access token.
type: how-to
related:
  - ai-and-apis/mcp-server
  - ai-and-apis/oauth
  - ai-and-apis/access
  - ai-and-apis/mcp-tools
prerequisites:
  - ai-and-apis
---

Connect an AI client to the shop's panel, so it reads orders and products, and ships orders where you allow it, as you.

Before you start: the panel [serves an MCP server](mcp-server.md). Hosted clients, Claude and ChatGPT, connect from their own servers, so the panel must be reachable over HTTPS from the internet; Claude Code and VS Code connect from your machine.

## Find the server's URL

The server is at the panel's path followed by `/mcp`, as `https://shop.example.com/admin/mcp`, or under a tenant, `https://shop.example.com/admin/acme/mcp`. The account page's **AI access** section shows it beside each new token.

Each client signs in one of two ways:

- **OAuth**, when the panel's server has `Mcp::oauth()`: the client opens the panel's consent page in your browser, you choose what it may do, and the client keeps and refreshes its own tokens. See [Connect AI clients with OAuth](oauth.md).
- **A personal access token**, which you create on the account page and paste into the client as an `Authorization: Bearer` header. See [Give AI clients access](access.md).

Start with **Read**. A client that later needs to write asks for the wider scope, and you decide then.

## Connect Claude

In Claude, open the **Connectors** directory and choose **Add**, then **Add custom connector**:

1. Enter `https://shop.example.com/admin/mcp` and name the connector **Shop**.
2. Choose **OAuth** or **Sign in now**. Keep detected settings unless your server requires different ones.
3. Choose **Add**, then **Connect** if offered. Sign in on the panel's consent page and approve the scopes you need.

For a personal token, choose **API key** where offered and select **Send as: Authorization: Bearer**, entering the token alone. In dialogs that expose **Request headers**, add `Authorization` with the complete value `Bearer <token>`. Open **Advanced** if that section is collapsed. Some dialogs hide headers under **No sign-in**, so use their **API key** option instead.

On Team and Enterprise plans, an owner adds the connector in organization settings. Use OAuth so each member signs in as themselves. A fixed header credential is shared by everyone using that connector and acts as the token's owner.

Remove and add a connector again to change its authentication. Anthropic's [custom connector instructions](https://claude.com/docs/connectors/custom/add-unlisted) describe the dialogs.

## Connect Claude Code

Add the server with OAuth, then sign in from Claude Code:

```shell
claude mcp add --transport http shop https://shop.example.com/admin/mcp
```

```text
/mcp
```

`/mcp` lists the server as needing authentication; choose it and finish in the browser. Or add it with a token, kept in an environment variable rather than typed into your shell's history:

```shell
claude mcp add --transport http shop https://shop.example.com/admin/mcp \
  --header "Authorization: Bearer $SHOP_MCP_TOKEN"
```

`--scope project` writes the server to the project's shared `.mcp.json`; leave the token out of a shared file. Claude Code's [MCP guide](https://code.claude.com/docs/en/mcp) covers the other options.

## Connect ChatGPT

ChatGPT connects to custom MCP servers through OAuth, so the panel's server needs `Mcp::oauth()`:

1. Open ChatGPT's [plugins page](https://chatgpt.com/plugins), choose the plus button, then **Add custom MCP server**.
2. Name it and enter the server's URL under **Connection**.
3. Choose OAuth, then CIMD for a Client ID Metadata Document. The panel accepts it without pre-registering a client. DCR is another option when enabled on the panel.
4. Accept the warning and choose **Create as a plugin**, then sign in on the panel's consent page.
5. Install the resulting plugin and select it with `@` in a conversation.

Workspace permissions govern whether you can add and use the plugin. Halogen still requires its own confirmation for deletes and actions that require it. OpenAI's [custom MCP server guide](https://developers.openai.com/api/docs/guides/custom-mcp-server) describes installation and authentication.

## Connect VS Code

For a GitHub Copilot session in VS Code, use the portable configuration in `.mcp.json` at the workspace's root. With OAuth, the URL is enough:

```json {title=".mcp.json"}
{
  "mcpServers": {
    "shop": {
      "type": "http",
      "url": "https://shop.example.com/admin/mcp",
      "tools": ["*"]
    }
  }
}
```

Open **MCP: List Servers**, select the server in your session and complete its sign-in flow in the browser. With a token, send it from an environment variable, never as text in a shared file:

```json {title=".mcp.json"}
{
  "mcpServers": {
    "shop": {
      "type": "http",
      "url": "https://shop.example.com/admin/mcp",
      "headers": { "Authorization": "Bearer ${SHOP_MCP_TOKEN}" },
      "tools": ["*"]
    }
  }
}
```

The portable format uses `mcpServers` and `${NAME}` variables. Set `SHOP_MCP_TOKEN` in the environment where the Copilot session runs, including the remote host or container for a remote session. Editor-managed `.vscode/mcp.json` uses `servers` and `${env:NAME}`; it is a separate configuration format. VS Code's [MCP configuration reference](https://code.visualstudio.com/docs/agents/reference/mcp-configuration) lists the other files and fields.

## Check the connection

Ask the client what the shop holds. It calls `describe-resources`, which answers with the resources your grant reaches. With the [server guide's configuration](mcp-server.md#choose-what-each-resource-exposes), customers are absent because their `McpAccess` is `none()`. Then ask for "the pending orders, oldest first"; the client calls `list-records` with the `pending` list tab and a sort.

## Troubleshooting

### The client reports `401` on every call

The token expired or was revoked, or the client sends no `Authorization` header. Create a new token, or remove and add the connector again to sign in.

### The client connects but lists no write tools

The credential holds `read` alone, or no resource's `McpAccess` opens a write. A client asks for a wider scope when it needs one; with a token, create one with the scope.

### Claude or ChatGPT can't reach the server

The panel isn't reachable from the internet, or a firewall allows only your office's addresses. Hosted clients connect from their own servers; expose the panel over HTTPS, or use Claude Code or VS Code from a machine that reaches it.

## See also

- Guide: [Serve an MCP server](mcp-server.md)
- Guide: [Connect AI clients with OAuth](oauth.md)
- Guide: [Give AI clients access](access.md)
- Reference: [MCP tools](mcp-tools.md)
