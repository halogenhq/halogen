// @vitest-environment jsdom
import type { App } from '@modelcontextprotocol/ext-apps';
import { afterEach, describe, expect, it, vi } from 'vitest';
import type { McpScreen } from './contract.gen';
import { applyHostContext, connectToMcpClient, mcpHttpClient, openThroughClient, readMcpDocument } from './mcp-screen';

const listeners: Record<string, (params: unknown) => void> = {};
const openLink = vi.fn();
vi.mock('@modelcontextprotocol/ext-apps', async (original) => ({
    ...(await original<typeof import('@modelcontextprotocol/ext-apps')>()),
    App: class {
        openLink = openLink;
        connect = () => Promise.resolve();
        getHostContext = () => ({ theme: 'dark' });
        addEventListener = ((name: string, listener: (params: unknown) => void) => {
            listeners[name] = listener;
        }) as App['addEventListener'];
    },
}));

const screen = {
    v: 'a1',
    panel: { url: 'https://example.com/admin' },
    data: { '0': { type: 'stats', stats: { stats: [] } } },
} as unknown as McpScreen;
const answered = (_meta?: object, isError = false) => listeners.toolresult({ content: [], _meta, isError });

afterEach(() => {
    document.documentElement.removeAttribute('style');
    document.documentElement.className = '';
    document.body.innerHTML = '';
});

describe("a card's document", () => {
    it('reads the words that the server wrote into it', () => {
        document.body.innerHTML = '<script type="application/json">{"v":"a1","locale":"en","messages":{}}</script>';
        expect(readMcpDocument()).toEqual({ v: 'a1', locale: 'en', messages: {} });
    });

    it("takes the call's answer, and knows one of another build", async () => {
        const [ready, stale] = ['a1', 'b2'].map((v) => {
            const { answer } = connectToMcpClient({ v });
            answered({ 'halogenhq.dev/screen': screen });
            return answer;
        });
        expect(await ready).toEqual({ status: 'ready', screen });
        expect(await stale).toEqual({ status: 'stale', screen });
        const refused = connectToMcpClient({ v: 'a1' }).answer;
        answered(undefined, true);
        expect(await refused).toEqual({ status: 'failed' });
        expect(document.documentElement.classList.contains('dark')).toBe(true);
    });

    it("follows the client's theme and variables, one change at a time", () => {
        const { style, classList } = document.documentElement;
        applyHostContext({ theme: 'dark', styles: { variables: { '--color-text-primary': '#eee' } as never } });
        applyHostContext({ theme: 'light' });
        expect(classList.contains('dark')).toBe(false);
        expect(style.getPropertyValue('--foreground')).toBe('#eee');
        expect(style.getPropertyValue('--card')).toBe('');
    });

    it('answers a part with its data, and asks no server for anything else', async () => {
        const client = mcpHttpClient(screen);
        const ask = (url: string) => client.request({ url, method: 'get' } as Parameters<typeof client.request>[0]);
        expect(JSON.parse((await ask('0')).data as string)).toEqual({ type: 'stats', stats: { stats: [] } });
        await expect(ask('https://example.com')).rejects.toThrow('A card has no server');
    });

    it('leaves out what has no clipboard and no server, and no value of its name', async () => {
        const column = { component: 'TextColumn', name: 'slug', copyable: true };
        const table = {
            resource: { table: { columns: [column] } },
            records: {
                data: [{ id: 1, copyable: true, $cells: { slug: { peek: '/admin/posts/1/peek', url: '/a' } } }],
            },
            recordUrls: { '1': '/admin/posts/1', '2': null },
        };
        const client = mcpHttpClient({ ...screen, data: { '0': { type: 'table', table } } } as unknown as McpScreen);
        const { data } = await client.request({ url: '0', method: 'get' } as Parameters<typeof client.request>[0]);
        expect(JSON.parse(data as string).table).toEqual({
            resource: { table: { columns: [{ component: 'TextColumn', name: 'slug' }] } },
            records: { data: [{ id: 1, copyable: true, $cells: { slug: { url: '/a' } } }] },
            recordUrls: { '1': 'https://example.com/admin/posts/1', '2': null },
        });
    });

    it('opens a link through the client', () => {
        const open = vi.fn();
        const stop = openThroughClient(open, 'https://example.com/admin');
        document.body.innerHTML = '<a href="/admin/posts/1"><span>Post</span></a>';
        const click = new MouseEvent('click', { bubbles: true, cancelable: true });
        document.querySelector('span')!.dispatchEvent(click);
        expect(open).toHaveBeenCalledExactlyOnceWith('https://example.com/admin/posts/1');
        expect(click.defaultPrevented).toBe(true);
        stop();
    });
});
