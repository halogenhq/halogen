// Linh Tran's AI client draws what she asks for as a card in its chat: the posts that are ready with their count, and
// one of them whole. The client is the MCP Apps extension's own bridge, which frames the panel's document on another
// origin under the policy that the extension gives a document that asks for nothing, so the card reaches no server. It
// holds under Claude's colors in both modes, on a phone too, and its button opens the panel's list of the same posts.
// A client of an earlier version of the protocol gets the tool by the ID of its session. The token is named for the run
// and revoked at the end.
import { readFileSync } from 'node:fs';

import {
    Client,
    StreamableHTTPClientTransport,
    type CallToolResult,
    type ClientCapabilities,
    type JSONRPCMessage,
} from '@modelcontextprotocol/client';
import { AppBridge } from '@modelcontextprotocol/ext-apps/app-bridge';
import type { Page } from '@playwright/test';

import { fill, words } from './forge';
import { audit, expect, staff, test, toast } from './support';

test.use({ storageState: staff('admin') });

const CLIENT = 'https://ai-client.test/';
const SANDBOX = 'https://sandbox.ai-client.test/';
const POLICY =
    "default-src 'none'; script-src 'self' 'unsafe-inline'; style-src 'self' 'unsafe-inline'; " +
    "img-src 'self' data:; media-src 'self' data:; connect-src 'none'";
const DRAWS: ClientCapabilities = {
    extensions: { 'io.modelcontextprotocol/ui': { mimeTypes: ['text/html;profile=mcp-app'] } },
};
const claude = JSON.parse(
    readFileSync(new URL('../../packages/core/test/mcp-clients.json', import.meta.url), 'utf8'),
).claude;

async function connect(server: URL, token: string, version: string, capabilities = DRAWS) {
    const client = new Client(
        { name: 'halogen-browser', version: '1.0.0' },
        {
            capabilities,
            versionNegotiation: { mode: version === '2026-07-28' ? { pin: version } : 'legacy' },
        },
    );
    await client.connect(new StreamableHTTPClientTransport(server, { authProvider: { token: async () => token } }));
    return client;
}

const toolNames = async (client: Client) => (await client.listTools()).tools.map((tool) => tool.name);

// Frames `html` in `page` as a client does, gives it the call's answer, and returns the links that the card asks for.
async function draw(page: Page, html: string, answer: CallToolResult) {
    const listener = `<script>addEventListener('message', (event) => {
        if (event.source === frames[0]) fromCard(event.data);
    });</script>`;
    await page.route(CLIENT, (route) =>
        route.fulfill({
            contentType: 'text/html',
            body: `<!doctype html><html lang="en"><title>Chat</title><body style="margin: 0">${listener}</body></html>`,
        }),
    );
    await page.route(SANDBOX, (route) =>
        route.fulfill({
            contentType: 'text/html',
            body: html,
            headers: { 'content-security-policy': POLICY },
        }),
    );
    const opened: string[] = [];
    const bridge = new AppBridge(
        null,
        { name: 'halogen-browser', version: '1.0.0' },
        { openLinks: {} },
        { hostContext: { theme: 'light', styles: { variables: claude } } },
    );
    bridge.onopenlink = async ({ url }) => {
        opened.push(url);
        return {};
    };
    bridge.onsizechange = ({ height }) =>
        void page.evaluate((height) => {
            document.querySelector('iframe')!.style.height = `${height}px`;
        }, height);
    bridge.oninitialized = () => void bridge.sendToolResult(answer);
    const transport = {
        onmessage: undefined as ((message: JSONRPCMessage) => void) | undefined,
        start: async () => {},
        close: async () => {},
        send: (message: JSONRPCMessage) =>
            page.evaluate((message) => frames[0].postMessage(message, '*'), message as object),
    };
    await page.exposeFunction('fromCard', (message: JSONRPCMessage) => transport.onmessage?.(message));
    await page.goto(CLIENT);
    await bridge.connect(transport);
    await page.evaluate((src) => {
        const frame = document.createElement('iframe');
        frame.title = 'Card';
        frame.sandbox.add('allow-scripts', 'allow-same-origin');
        Object.assign(frame.style, { display: 'block', width: '100%', border: '0' });
        frame.src = src;
        document.body.append(frame);
    }, SANDBOX);
    return { bridge, opened, card: page.frameLocator('iframe') };
}

test('an AI client draws the posts that are ready as a card', async ({ baseURL, browser, page, run }) => {
    const t = words('en');
    await page.goto('/admin/forge/profile');
    const section = page.getByRole('region', { name: t['ai.title'] });
    const modal = page.getByRole('dialog', { name: t['ai.tokens.new'] });
    const name = `Chat with cards ${run}`;
    await section.getByRole('button', { name: t['ai.tokens.new'] }).click();
    await modal.getByLabel(t['ai.tokens.name']).fill(name);
    await modal.getByRole('button', { name: t['ai.tokens.create'] }).click();
    const created = page.getByRole('dialog', { name: t['ai.tokens.created'] });
    const token = await created.getByLabel(t['ai.tokens.token'], { exact: true }).inputValue();
    await created.getByRole('button', { name: t['ai.tokens.done'] }).click();

    const server = new URL('/admin/forge/mcp', baseURL);
    const client = await connect(server, token, '2026-07-28');
    const { tools } = await client.listTools();
    const tool = tools.find((tool) => tool.name === 'show-screen');
    const { resourceUri } = tool?._meta?.ui as { resourceUri: string };
    const [document] = (await client.readResource({ uri: resourceUri })).contents as {
        text: string;
    }[];

    const filters = { stage: ['ready'] };
    const list = { resource: 'posts', filters, sort: 'title', per_page: 3 };
    const { structuredContent } = await client.callTool({ name: 'list-records', arguments: list });
    const { records } = structuredContent as { records: { key: string; title: string }[] };
    const [first] = records;
    const answer = await client.callTool({
        name: 'show-screen',
        arguments: {
            title: 'Ready to publish',
            parts: [
                {
                    type: 'stats',
                    stats: [{ label: 'Waiting', resource: 'posts', aggregate: 'count', filters }],
                },
                { type: 'table', heading: 'By title', ...list, columns: ['title', 'stage'] },
                { type: 'record', resource: 'posts', key: first.key },
            ],
        },
    });
    expect(answer.isError ?? false, JSON.stringify(answer.content)).toBe(false);

    const context = await browser.newContext();
    const chat = await context.newPage();
    const requested: string[] = [];
    chat.on('request', (request) => requested.push(request.url()));
    const { bridge, card, opened } = await draw(chat, document.text, answer as CallToolResult);
    const screen = card.getByRole('main', { name: 'Ready to publish' });
    await expect(screen.getByRole('heading', { name: 'Ready to publish' })).toBeVisible();
    await expect(screen.getByText('Waiting')).toBeVisible();
    for (const { title } of records) await expect(screen.getByText(title).first()).toBeVisible();
    const asOf = new RegExp(`^${fill(t['screens.read_at'], { time: '.+' })}$`);
    await expect(screen.getByText(asOf)).toBeVisible();

    await audit(chat, "a card in Claude's light colors");
    bridge.setHostContext({ theme: 'dark', styles: { variables: claude } });
    await expect(card.locator('html')).toHaveClass(/\bdark\b/);
    // A badge fades to its dark colors, and the audit waits for the page's own animations alone.
    await screen.evaluate(({ ownerDocument }) =>
        Promise.all(ownerDocument.getAnimations().map((animation) => animation.finished)),
    );
    await audit(chat, "a card in Claude's dark colors");
    for (const width of [375, 760]) {
        await chat.setViewportSize({ width, height: 900 });
        const overflow = () =>
            screen.evaluate(({ ownerDocument: { documentElement: root } }) => [
                root.scrollWidth - root.clientWidth,
                root.scrollHeight - root.clientHeight,
            ]);
        await expect.poll(overflow, `the card fits a frame of ${width} pixels`).toEqual([0, 0]);
    }

    // The sandbox lets the card go nowhere: it asks the client, which opens the panel in the browser that Linh is in.
    await screen
        .getByRole('link', { name: t['screens.open_in_panel'] })
        .or(screen.getByRole('button', { name: t['screens.open_in_panel'] }))
        .click();
    await expect.poll(() => opened).toHaveLength(1);
    expect(requested.filter((url) => /^(https?|wss?):/.test(url))).toEqual([CLIENT, SANDBOX]);
    await page.goto(opened[0]);
    await expect(page.getByRole('main').getByText(first.title, { exact: true }).first()).toBeVisible();
    expect(new URL(opened[0]).pathname).toBe('/admin/forge/posts');

    // The same user's other clients: one of an earlier version, and one that draws no card.
    const earlier = await connect(server, token, '2025-11-25');
    expect(await toolNames(earlier)).toContain('show-screen');
    const plain = await connect(server, token, '2026-07-28', {});
    expect(await toolNames(plain)).not.toContain('show-screen');

    await page.goto('/admin/forge/profile');
    await section.getByRole('button', { name: `${t['ai.revoke']} ${name}` }).click();
    await page.getByRole('alertdialog').getByRole('button', { name: t['ai.revoke'] }).click();
    await toast(page, t['ai.tokens.revoked']).waitFor();
    await Promise.all([client, earlier, plain].map((client) => client.close()));
});
