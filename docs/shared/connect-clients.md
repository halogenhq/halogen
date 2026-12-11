---
title: Connect Claude, ChatGPT and VS Code
description: Connect Claude, Claude Code, ChatGPT and VS Code to the panel’s MCP endpoint through OAuth or bearer-token authentication.
type: how-to
related:
  - integrations/mcp-server
  - integrations/oauth
  - integrations/access
  - testing/mcp
prerequisites:
  - integrations
---

Connect an AI client to Shop's MCP endpoint with your own scoped credential.

Before you start: configure the panel’s MCP server on an address your client can reach. Hosted Claude and ChatGPT connections require an internet-reachable HTTPS endpoint; Claude Code and VS Code connect from their execution environment.

## Find the endpoint and choose authentication

Use the panel URL followed by `/mcp`, for example `https://shop.example.com/admin/mcp`. Tenant panels use `https://shop.example.com/admin/acme/mcp`. The account page's **AI access** section displays the address when creating a token.

Choose [OAuth](../rust/integrations/oauth.md) for browser sign-in and scoped consent when the panel enables `Mcp::oauth()`. For a client that accepts bearer headers, create a [personal access token](../rust/integrations/access.md) and send it as `Authorization: Bearer <token>`. Begin with Read and grant additional scopes when needed.

## Connect Claude

Open **Connectors**, choose **Add**, then **Add custom connector**. Enter the endpoint and name it **Shop**. Keep detected OAuth settings, add the connector and choose **Connect** to approve access in the panel.

For a token, select **API key** and **Send as: Authorization: Bearer** where offered. If the dialog provides **Request headers**, add `Authorization` with the full `Bearer <token>` value. An owner configures organization connectors on Team and Enterprise plans. OAuth gives members individual identities; a fixed credential acts as its owner for everyone using it. See Anthropic's [custom connector instructions](https://claude.com/docs/connectors/custom/add-unlisted) for the available dialogs.

## Connect Claude Code

Add the HTTP endpoint:

```shell
claude mcp add --transport http shop https://shop.example.com/admin/mcp
```

In Claude Code, open the MCP menu and complete the server's browser sign-in:

```text
/mcp
```

For personal-token authentication, set `SHOP_MCP_TOKEN` in your environment and add the header:

```shell
claude mcp add --transport http shop https://shop.example.com/admin/mcp \
  --header "Authorization: Bearer $SHOP_MCP_TOKEN"
```

`--scope project` writes shared configuration to `.mcp.json`. Keep credentials out of shared files. The [Claude Code MCP guide](https://code.claude.com/docs/en/mcp) describes configuration scopes and authentication.

## Connect ChatGPT

Enable OAuth on the panel, then add its MCP endpoint as a plugin:

1. Open the [plugins page](https://chatgpt.com/plugins), select the plus button and **Add custom MCP server**.
2. Enter a name and the endpoint under **Connection**.
3. Choose OAuth with CIMD. The panel resolves the Client ID Metadata Document without pre-registration. DCR is available when enabled on the panel.
4. Review the warning, choose **Create as a plugin** and approve access on the panel's consent page.
5. Install the plugin and select it with `@` in a conversation.

Workspace permissions govern access. Halogen's confirmation applies to deletes and actions requiring approval. OpenAI's [custom MCP server guide](https://developers.openai.com/api/docs/guides/custom-mcp-server) covers installation and authentication.

## Connect VS Code

For a Copilot session, create portable configuration in the workspace-root `.mcp.json`. OAuth needs the endpoint alone:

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

Open **MCP: List Servers**, select Shop and complete browser sign-in. To use a personal token, configure an environment-variable header instead:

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

The portable format uses `mcpServers` and `${NAME}` interpolation. Set `SHOP_MCP_TOKEN` where the session runs, including its remote host or container. Editor-managed `.vscode/mcp.json` instead uses `servers` and `${env:NAME}`. The [MCP configuration reference](https://code.visualstudio.com/docs/agents/reference/mcp-configuration) describes both formats.

## Check the connection

Ask which resources Shop exposes. `describe-resources` returns the resources reachable through your grant and policies. With the [resource exposure example](../rust/integrations/mcp-server.md#choose-what-each-resource-exposes), customers are absent. Then ask for pending orders, oldest first: the client can use `list-records` with the `pending` read and an ascending sort.

## Troubleshooting

### Every call returns `401`

Check that the client sends the bearer header and the token has not expired or been revoked. Replace the token, or reconnect through OAuth.

### The connection has no write tools

The credential may grant only `read`, or the resources may expose no writes. Check both the grant and `McpAccess`. Obtain another personal token or wider OAuth consent for the required scope.

### A hosted client cannot reach the endpoint

Check public HTTPS access and firewall rules. Hosted clients connect from their servers; a URL reachable only from your office or laptop needs a client running within that network.

## See also

- Guide: [Serve an MCP server](../rust/integrations/mcp-server.md)
- Guide: [Connect AI clients with OAuth](../rust/integrations/oauth.md)
- Guide: [Give AI clients access](../rust/integrations/access.md)
- Reference: [MCP tools](../rust/testing/mcp.md)
