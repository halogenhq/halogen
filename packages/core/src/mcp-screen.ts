/** @module @internal */

// `@halogenhq/core/mcp-screen`: a screen as a card in an AI client, by the MCP Apps extension. The card's document talks
// to the client that frames it through the extension's own `App`, and to no server.
import type { HttpClient } from '@inertiajs/core';
import { HttpNetworkError, router } from '@inertiajs/core';
import { registerCatalog } from './catalog';
import type { Catalog, CellState, McpScreen, Panel, Resource, ResourceRecord, ScreenPartData } from './contract.gen';
import { VERSION } from './version';

// What the server writes into the document, in its `<script type="application/json">`.
type McpDocument = { v: string; locale: string; messages: Catalog };

// `stale` for an answer of another build, in an old chat or after a deploy, whose data this document may misread.
type McpAnswer = { status: 'ready' | 'stale'; screen: McpScreen } | { status: 'failed' };

// What the card uses of the extension's `App`. The renderer's document brings the class, so that whoever installs a
// package of Halogen's doesn't install the protocol's SDK with it.
type McpHostContext = { theme?: 'light' | 'dark'; styles?: { variables?: Partial<Record<string, string>> } };
type McpApp = {
    addEventListener(
        event: 'toolresult',
        listener: (result: { _meta?: Record<string, unknown>; isError?: boolean }) => void,
    ): void;
    addEventListener(event: 'toolcancelled', listener: () => void): void;
    addEventListener(event: 'hostcontextchanged', listener: (context: McpHostContext) => void): void;
    connect(): Promise<void>;
    getHostContext(): McpHostContext | undefined;
    openLink(link: { url: string }): Promise<unknown>;
};
type McpAppClass = new (
    info: { name: string; version: string },
    capabilities: object,
    options: { autoResize: boolean; webMcpBridge: boolean },
) => McpApp;

type McpClient = {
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

export function connectToMcpClient(App: McpAppClass, { v }: Pick<McpDocument, 'v'>): McpClient {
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
export const CLIENT_TOKENS: Record<string, `--${string}`> = {
    '--background': '--color-background-primary',
    '--card': '--color-background-primary',
    '--popover': '--color-background-primary',
    '--muted': '--color-background-secondary',
    '--secondary': '--color-background-secondary',
    '--accent': '--color-background-secondary',
    '--foreground': '--color-text-primary',
    '--muted-foreground': '--color-text-secondary',
    '--border': '--color-border-tertiary',
    '--ring': '--color-ring-primary',
    '--radius': '--border-radius-lg',
    '--font-sans': '--font-sans',
};

// A change brings only what changed.
export function applyHostContext(context: McpHostContext | undefined): void {
    if (context?.theme) {
        document.documentElement.style.colorScheme = context.theme;
        document.documentElement.classList.toggle('dark', context.theme === 'dark');
    }
    const variables = context?.styles?.variables;
    if (!variables) return;
    for (const [token, variable] of Object.entries(CLIENT_TOKENS)) {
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

// The sandbox keeps the clipboard from the card, and no server answers its previews of related records.
function forCard(part: ScreenPartData, panelUrl: string): ScreenPartData {
    const still = (resource: Resource) =>
        JSON.parse(
            JSON.stringify(resource, (name, value: unknown) => (name === 'copyable' ? undefined : value)),
        ) as Resource;
    if (part.type === 'record') return { ...part, record: { ...part.record, resource: still(part.record.resource) } };
    if (part.type !== 'table') return part;
    const { resource, records, recordUrls } = part.table;
    const rows = (records.data as ResourceRecord[]).map(({ $cells, ...row }) =>
        $cells
            ? {
                  ...row,
                  $cells: mapValues($cells as Record<string, CellState>, (cell) => ({ ...cell, peek: undefined })),
              }
            : row,
    );
    return {
        ...part,
        table: {
            ...part.table,
            resource: still(resource),
            records: { ...records, data: rows } as typeof records,
            ...(recordUrls && { recordUrls: mapValues(recordUrls, (url) => url && new URL(url, panelUrl).href) }),
        },
    };
}

const mapValues = <From, To>(values: Record<string, From>, map: (value: From) => To): Record<string, To> =>
    Object.fromEntries(Object.entries(values).map(([name, value]) => [name, map(value)]));

// Answers a part's request with the data that came with the screen. Anything else has no server to go to.
export function mcpHttpClient({ data, panel }: McpScreen): HttpClient {
    return {
        async request({ url }) {
            const part = data[url];
            if (!part) throw new HttpNetworkError('A card has no server', url);
            return { status: 200, headers: {}, data: JSON.stringify(forCard(part, panel.url)) };
        },
    };
}

// Every link and visit of the card opens in the panel, at `panelUrl`, through the client: the sandbox lets the frame go
// nowhere, and its document has no origin for a link that names none.
export function openThroughClient(open: McpClient['open'], panelUrl: string): () => void {
    const stopVisits = router.on('before', ({ detail: { visit } }) => {
        if (!visit.prefetch) open(visit.url.href);
        return false;
    });
    const onClick = (event: MouseEvent) => {
        const link = event.target instanceof Element ? event.target.closest('a[href]') : null;
        if (!(link instanceof HTMLAnchorElement)) return;
        event.preventDefault();
        event.stopPropagation();
        open(new URL(link.getAttribute('href')!, panelUrl).href);
    };
    document.addEventListener('click', onClick, true);
    return () => {
        stopVisits();
        document.removeEventListener('click', onClick, true);
    };
}
