// `@halogenhq/core/mcp-screen`: a screen as a card in an AI client, by the MCP Apps extension. The card's document talks
// to the client that frames it through the extension's own `App`, and to no server.
import { App, applyDocumentTheme, type McpUiHostContext } from '@modelcontextprotocol/ext-apps';
import type { HttpClient } from '@inertiajs/core';
import { HttpNetworkError, router } from '@inertiajs/core';
import { registerCatalog } from './catalog';
import type { Catalog, McpScreen, Panel, Resource, ScreenPartData } from './contract.gen';
import { VERSION } from './version';

// What the server writes into the document, in its `<script type="application/json">`.
export type McpDocument = { v: string; locale: string; messages: Catalog };

// `stale` for an answer of another build, in an old chat or after a deploy, whose data this document may misread.
export type McpAnswer = { status: 'ready' | 'stale'; screen: McpScreen } | { status: 'failed' };

export type McpClient = {
    // Resolves once, with the answer of the tool's call.
    answer: Promise<McpAnswer>;
    // Asks the client to open a page of the panel, which may ask the user first.
    open: (url: string) => void;
};

const SCREEN = 'halogenhq.dev/screen';
const CATALOG = 'mcp-screen';

export function readMcpDocument(): McpDocument {
    return JSON.parse(document.querySelector('script[type="application/json"]')?.textContent || '{}') as McpDocument;
}

export function connectToMcpClient({ v }: Pick<McpDocument, 'v'>): McpClient {
    // No tool of the card goes to the browser's agent (D54), and the client sizes the frame by the card's height.
    const app = new App({ name: 'halogen', version: String(VERSION) }, {}, { autoResize: true, webMcpBridge: false });
    const answer = new Promise<McpAnswer>((resolve) => {
        app.addEventListener('toolresult', ({ _meta, isError }) => {
            const screen = isError ? undefined : (_meta?.[SCREEN] as McpScreen | undefined);
            resolve(screen ? { status: screen.v === v ? 'ready' : 'stale', screen } : { status: 'failed' });
        });
        app.addEventListener('toolcancelled', () => resolve({ status: 'failed' }));
    });
    app.addEventListener('hostcontextchanged', applyHostContext);
    void app.connect().then(() => applyHostContext(app.getHostContext()));
    return { answer, open: (url) => void app.openLink({ url }) };
}

// The client's variable that each token takes, where the client gives it. The colours that mean something, such as a
// badge's, stay Halogen's in each mode, and so do the sizes, which the components are drawn for.
const TOKENS: Record<string, `--${string}`> = {
    '--background': '--color-background-primary',
    '--card': '--color-background-primary',
    '--popover': '--color-background-primary',
    '--muted': '--color-background-secondary',
    '--secondary': '--color-background-secondary',
    '--accent': '--color-background-secondary',
    '--foreground': '--color-text-primary',
    '--muted-foreground': '--color-text-secondary',
    '--border': '--color-border-primary',
    '--ring': '--color-ring-primary',
    '--radius': '--border-radius-lg',
    '--font-sans': '--font-sans',
};

// A change brings only what changed.
export function applyHostContext(context: McpUiHostContext | undefined): void {
    if (context?.theme) {
        applyDocumentTheme(context.theme);
        document.documentElement.classList.toggle('dark', context.theme === 'dark');
    }
    const variables = context?.styles?.variables as Record<string, string | undefined> | undefined;
    if (!variables) return;
    for (const [token, variable] of Object.entries(TOKENS)) {
        const value = variables[variable];
        if (value) document.documentElement.style.setProperty(token, value);
    }
}

// The panel's shared props, as far as a card's parts read them. Its address stands for its path, so that every link that
// a part builds holds the panel's origin, which the sandboxed document doesn't have.
export function mcpPanel({ panel }: McpScreen, { messages }: McpDocument): Partial<Panel> {
    registerCatalog(CATALOG, messages);
    return {
        brandName: panel.brandName,
        path: panel.url,
        locale: panel.locale,
        formattingLocale: panel.formattingLocale,
        timezone: panel.timezone,
        catalogUrl: CATALOG,
        density: 'comfortable',
    };
}

// The sandbox keeps the clipboard from the card.
function withoutCopying(part: ScreenPartData): ScreenPartData {
    const still = <Drawn extends { resource: Resource }>(drawn: Drawn): Drawn => ({
        ...drawn,
        resource: JSON.parse(
            JSON.stringify(drawn.resource, (name, value: unknown) => (name === 'copyable' ? undefined : value)),
        ) as Resource,
    });
    if (part.type === 'table') return { ...part, table: still(part.table) };
    return part.type === 'record' ? { ...part, record: still(part.record) } : part;
}

// Answers a part's request with the data that came with the screen. Anything else has no server to go to.
export function mcpHttpClient({ data }: McpScreen): HttpClient {
    return {
        async request({ url }) {
            const part = data[url];
            if (!part) throw new HttpNetworkError('A card has no server', url);
            return { status: 200, headers: {}, data: JSON.stringify(withoutCopying(part)) };
        },
    };
}

// Every link and visit of the card opens in the panel, through the client: the sandbox lets the frame go nowhere.
export function openThroughClient(open: McpClient['open']): () => void {
    const stopVisits = router.on('before', ({ detail: { visit } }) => {
        if (!visit.prefetch) open(visit.url.href);
        return false;
    });
    const onClick = (event: MouseEvent) => {
        const link = event.target instanceof Element ? event.target.closest('a[href]') : null;
        if (!(link instanceof HTMLAnchorElement)) return;
        event.preventDefault();
        event.stopPropagation();
        open(link.href);
    };
    document.addEventListener('click', onClick, true);
    return () => {
        stopVisits();
        document.removeEventListener('click', onClick, true);
    };
}
