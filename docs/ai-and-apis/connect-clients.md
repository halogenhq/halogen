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

In Claude on the web or the desktop app, open **Settings**, then **Connectors**, and choose **Add custom connector**:

1. Name it, such as "Shop", and enter the server's URL.
2. With OAuth, leave the client ID and secret empty, so Claude registers itself with the panel's authorization server. With a token, add the `Authorization` header with `Bearer` and the token under the dialog's request headers.
3. Choose **Connect**. With OAuth, the panel's consent page opens: sign in, narrow the scopes and resources, and choose **Allow**.

On Team and Enterprise plans, an owner adds the connector for the organization, and each member then connects with their own account, so each acts as themselves. A connector's authentication can't be edited after it's added: remove it and add it again. Claude's [custom connectors guide](https://claude.com/docs/connectors/custom/remote-mcp) has the current dialog.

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
3. Choose OAuth. ChatGPT identifies itself with a Client ID Metadata Document, which the panel's server accepts with no setup, or with Dynamic Client Registration where the server offers it.
4. Accept the warning and choose **Create as a plugin**, then sign in on the panel's consent page.

ChatGPT asks you before each call of a tool that isn't marked read-only. Halogen marks its read tools with `readOnlyHint`, so listing orders runs at once, and shipping one asks you first, in ChatGPT and again through the panel's own confirmation when the action requires it. OpenAI's [developer mode guide](https://developers.openai.com/api/docs/guides/developer-mode) has the current steps and the plans that offer them.

## Connect VS Code

GitHub Copilot in VS Code reads MCP servers from `.mcp.json` at the workspace's root. With OAuth, the URL is enough:

```json {title=".mcp.json"}
{
  "mcpServers": {
    "shop": {
      "type": "http",
      "url": "https://shop.example.com/admin/mcp"
    }
  }
}
```

When the server answers that it needs sign-in, choose **Authenticate** among the server's actions, and finish on the panel's consent page. With a token, send it from an environment variable, never as text in a shared file:

```json {title=".mcp.json"}
{
  "mcpServers": {
    "shop": {
      "type": "http",
      "url": "https://shop.example.com/admin/mcp",
      "headers": { "Authorization": "Bearer ${SHOP_MCP_TOKEN}" }
    }
  }
}
```

VS Code's [MCP configuration reference](https://code.visualstudio.com/docs/agents/reference/mcp-configuration) lists the other files and fields.

## Check the connection

Ask the client what the shop holds. It calls `describe-resources`, which answers with the resources your grant reaches: orders, products and categories in Shop, and never customers, whose `McpAccess` is `none()`. Then ask for "the pending orders, oldest first"; the client calls `list-records` with the orders' `pending` filter and a sort.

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
