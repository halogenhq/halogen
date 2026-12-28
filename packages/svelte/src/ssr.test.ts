// @vitest-environment jsdom
// The server renders without an address, so the browser's is another than the one that it stands for (`pageAddress`).
// @vitest-environment-options { "url": "http://panel.test/" }
import { isScene, type CorpusCase, type ResourcePageScene, type Scene } from '@halogenhq/conformance';
import { iconNode, keepPageIconNodes, type Resource, managerProp } from '@halogenhq/core';
import messages from '@halogenhq/core/lang/en.json';
import { http, type InertiaAppSSRResponse, type Page } from '@inertiajs/core';
import { createInertiaApp } from '@inertiajs/svelte';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { afterAll, afterEach, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';
import { flushSync, hydrate, tick, unmount } from 'svelte';
import PanelApp from '@/components/panel-app.svelte';
import { whenLoaded } from '@/lib/loading';
import { appOptions, loadPage } from '@/lib/panel-app';
import { providePanel } from '@/lib/panel-context.svelte';
import { markHydrated } from '@/lib/use-hydrated.svelte';
import { scenePage } from '@halogenhq/conformance/scene';

vi.unmock('@inertiajs/svelte');
vi.unmock('@/lib/panel-context.svelte');

// What the browser's lazy parts wait for before their code comes.
const code = vi.hoisted(() => ({ arrives: Promise.resolve() }));
vi.mock('@/lib/lazy', async (original) => {
    const actual = await original<typeof import('@/lib/lazy')>();
    const held: typeof actual.lazyPart = (load, name) => actual.lazyPart(() => code.arrives.then(load), name);
    return { ...actual, lazyPart: held };
});

const VERSION = 'build-1';

const post = { id: 1, title: 'Rust in production' };
const base = {
    v: 1,
    slug: 'posts',
    modelLabel: 'post',
    pluralModelLabel: 'posts',
    navigationLabel: 'Posts',
    recordRouteKeyName: 'id',
    recordTitleAttribute: 'title',
    form: { columns: { default: 1 }, components: [] },
    table: {
        columns: [{ component: 'TextColumn', name: 'title', label: 'Title' }],
        filters: [],
        filtersLayout: 'dropdown',
        filtersFormColumns: { default: 1 },
        maxSelectableRecords: 100,
        recordActions: [],
        toolbarActions: [],
        headerActions: [],
        paginationPageOptions: [10],
        defaultPaginationPageOption: 10,
    },
} as unknown as Resource;

const resourcePage = (scene: Pick<ResourcePageScene, 'resourcePage'> & Partial<ResourcePageScene>) =>
    ({ headerActions: [], resource: base, record: post, records: [post], ...scene }) as ResourcePageScene;

const COMPONENTS: Record<ResourcePageScene['resourcePage'], string> = {
    index: 'Halogen/Resources/Index',
    create: 'Halogen/Resources/Create',
    edit: 'Halogen/Resources/Edit',
    view: 'Halogen/Resources/View',
};

// In the panel's whole layout, which a scene's page leaves out.
function page(component: string, scene: Scene, more: object = {}): Page {
    const { url, props } = scenePage(scene);
    const panel = {
        ...(props.panel as object),
        withoutNavigation: false,
        withoutTopbar: false,
        sidebar: {},
        navigation: [
            { items: [{ label: 'Posts', url: '/admin/posts', icon: 'file-text', activePattern: '/admin/posts*' }] },
            {
                label: 'Community',
                collapsible: true,
                items: [{ label: 'Members', url: 'http://panel.test/admin/members', activePattern: '/admin/members*' }],
            },
        ],
        userMenu: { position: 'topbar', groups: [[{ label: 'Profile', url: '/admin/profile' }]] },
    };
    const auth = { user: { id: 1, name: 'Ada Lovelace', email: 'ada@example.com' } };
    const shown = { ...props, panel, auth, errors: {}, ...more };
    return {
        component,
        url,
        version: VERSION,
        props: { ...shown, iconNodes: drawingsIn(shown) },
        flash: {},
    } as unknown as Page;
}

// The drawings that a server sends for the icons that the props name, some of them in a record's values.
function drawingsIn(props: object) {
    const words = new Set(JSON.stringify(props).match(/(?<=")[a-z0-9-]+(?=")/g));
    return Object.fromEntries([...words].map((word) => [word, iconNode(word)]).filter(([, node]) => node));
}

// The page that shows what a case of the corpus holds.
function pageOf(scene: CorpusCase): Page {
    if (isScene(scene, 'list')) {
        const { resource, records, props } = scene;
        return page(COMPONENTS.index, resourcePage({ resourcePage: 'index', resource, records, props }));
    }
    if (isScene(scene, 'form')) {
        const { form, operation, record, props } = scene;
        const resource = { ...base, form } as Resource;
        return page(COMPONENTS[operation], resourcePage({ resourcePage: operation, resource, record, props }));
    }
    if (isScene(scene, 'infolist')) {
        const { infolist, record, props } = scene;
        const resource = { ...base, infolist } as Resource;
        return page(COMPONENTS.view, resourcePage({ resourcePage: 'view', resource, record, props }));
    }
    if (isScene(scene, 'widgets')) {
        const { props } = scenePage(scene);
        const index = resourcePage({ resourcePage: 'index' });
        return page(COMPONENTS.index, index, { ...widgetsOf(props), headerWidgets: scene.widgets });
    }
    return page('Halogen/Dashboard', scene);
}

const widgetsOf = (props: object) =>
    Object.fromEntries(Object.entries(props).filter(([key]) => key.startsWith('widget:')));

const corpora = Object.entries(
    import.meta.glob<{ cases: CorpusCase[] }>('../../../conformance/corpus/v*/*.json', {
        eager: true,
        import: 'default',
    }),
);

const index = scenePage(resourcePage({ resourcePage: 'index' })).props;
const list = resourcePage({ resourcePage: 'index' });

const cards = {
    ...base,
    table: {
        ...base.table,
        columnsLayout: [{ type: 'column', name: 'title' }],
        recordActions: ['edit', 'archive', 'delete'].map((name) => ({
            name,
            label: name,
            requiresConfirmation: false,
        })),
    },
} as unknown as Resource;
const counted = {
    ...base,
    table: {
        ...base.table,
        tabs: [
            { name: 'all', label: 'All', badgeCount: true },
            { name: 'drafts', label: 'Drafts', badgeCount: true },
        ],
        defaultTab: 'all',
    },
} as unknown as Resource;
const trend = { name: 'week', component: 'ChartWidget', heading: 'This week' };
const week = { type: 'bar', labels: ['News'], datasets: [{ label: 'Posts', data: [3] }] };

const pages: [string, Page][] = [
    [
        'cards whose rows share a menu',
        page(
            COMPONENTS.index,
            { ...list, resource: cards },
            { recordActions: { 1: { edit: {}, archive: {}, delete: {} } } },
        ),
    ],
    [
        "a list whose tabs' counts stand beside its chart",
        page(
            COMPONENTS.index,
            { ...list, resource: counted },
            { headerWidgets: [trend], 'widget:week': week, tabCounts: { all: 5, drafts: 2 } },
        ),
    ],
    ...corpora.flatMap(([path, { cases }]) =>
        cases.map((scene): [string, Page] => [`${path.split('/').pop()} ${scene.name}`, pageOf(scene)]),
    ),
    [
        'a list whose cells lead to a related record',
        page(
            'Halogen/Resources/Index',
            resourcePage({
                resourcePage: 'index',
                resource: {
                    ...base,
                    table: {
                        ...base.table,
                        columns: [
                            ...base.table.columns,
                            { component: 'TextColumn', name: 'user__name', label: 'Author' },
                        ],
                    },
                } as Resource,
                records: [
                    {
                        ...post,
                        user__name: 'Bao Le',
                        $cells: { user__name: { url: 'http://panel.test/admin/staff/4' } },
                    },
                ],
            }),
        ),
    ],
    [
        'a form whose tab holds a field that another shows',
        page(
            'Halogen/Resources/Create',
            resourcePage({
                resourcePage: 'create',
                record: undefined,
                resource: {
                    ...base,
                    form: {
                        columns: { default: 1 },
                        components: [
                            { component: 'TextInput', name: 'title', label: 'Title' },
                            {
                                component: 'Tabs',
                                children: [
                                    {
                                        component: 'Tab',
                                        label: 'Address',
                                        children: [
                                            {
                                                component: 'TextInput',
                                                name: 'slug',
                                                label: 'Slug',
                                                visibleWhen: { op: 'filled', field: 'title' },
                                            },
                                            { component: 'TextInput', name: 'path', label: 'Path' },
                                        ],
                                    },
                                ],
                            },
                        ],
                    },
                } as unknown as Resource,
            }),
        ),
    ],
    ['the home without a dashboard', page('Halogen/Dashboard', list, { dashboard: null })],
    [
        'the activity log',
        page('Halogen/Activity/Index', list, {
            recordUrls: {},
            records: { ...(index.records as object), data: [{ ...post, entry: { changes: [] } }] },
        }),
    ],
    [
        'a schema page',
        page('Halogen/Pages/Show', list, {
            page: {
                v: 1,
                slug: 'settings',
                title: 'Settings',
                submit: true,
                form: {
                    columns: { default: 1 },
                    components: [{ component: 'TextInput', name: 'title', label: 'Title' }],
                },
            },
            formActions: {},
            isProfile: false,
        }),
    ],
    [
        "a record's relation",
        page('Halogen/Resources/Related', list, {
            title: 'Comments',
            breadcrumbs: [{ title: 'Posts', url: '/admin/posts' }, { title: 'Comments' }],
            record: post,
            relation: { name: 'comments', label: 'Comments' },
            [managerProp('comments')]: {
                resource: { ...base, slug: 'comments' },
                optionLabels: {},
                records: index.records,
                can: index.can,
                recordActions: index.recordActions,
                query: index.query,
            },
        }),
    ],
];

let directory: string;
let rendered: (InertiaAppSSRResponse | null)[];
// What the server logged as it rendered them.
let logged: string[];
let app: object | undefined;

beforeAll(async () => {
    directory = mkdtempSync(join(tmpdir(), 'halogen-ssr-'));
    const { catalogUrl } = (pages[0][1].props as unknown as { panel: { catalogUrl: string } }).panel;
    writeFileSync(join(directory, 'package.json'), JSON.stringify({ type: 'module' }));
    writeFileSync(
        join(directory, 'halogen.json'),
        JSON.stringify({ messages: { [catalogUrl]: messages }, versions: [VERSION] }),
    );
    const stale = { ...pages[0][1], version: 'build-2' };
    const login = { ...pages[0][1], component: 'Halogen/Auth/Login' };
    const broken = { ...pages[0][1], props: { ...pages[0][1].props, resource: null } };
    const all = [...pages.map(([, value]) => value), stale, login, broken];
    writeFileSync(join(directory, 'pages.json'), JSON.stringify(all));
    execFileSync(process.execPath, [join(import.meta.dirname, 'test/server-render.mjs'), directory], {
        cwd: join(import.meta.dirname, '..'),
        env: { ...process.env, NODE_ENV: 'production' },
        stdio: 'inherit',
    });
    rendered = JSON.parse(readFileSync(join(directory, 'rendered.json'), 'utf8'));
    logged = JSON.parse(readFileSync(join(directory, 'logged.json'), 'utf8'));
    // Every chunk has run, so that what a page loads arrives within `waitFor`'s second.
    const chunks = import.meta.glob('./components/**/*.svelte');
    await Promise.all(Object.values(chunks).map((load) => load()));
}, 180_000);

afterAll(() => rmSync(directory, { recursive: true }));

beforeEach(() => {
    // What a page asks for once it shows never answers here.
    http.setClient({ request: () => new Promise(() => {}) });
});

afterEach(async () => {
    if (app) await unmount(app);
    app = undefined;
    document.body.replaceChildren();
    localStorage.clear();
    vi.restoreAllMocks();
});

const quoted = (value: unknown) =>
    value instanceof Element
        ? value.outerHTML.slice(0, 300)
        : value instanceof Node
          ? value.textContent
          : String(value);

// Takes the server's markup over as `app.ts` does, and answers what Svelte found to differ.
// `onceTakenOver` runs in the same task.
async function takeOver({ body }: InertiaAppSSRResponse, onceTakenOver?: () => void) {
    const problems: string[] = [];
    const report = (...values: unknown[]) => {
        if (/hydrat/i.test(values.map(String).join(' '))) problems.push(values.map(quoted).join(' '));
    };
    const spies = [
        vi.spyOn(console, 'warn').mockImplementation(report),
        vi.spyOn(console, 'error').mockImplementation(report),
    ];
    document.body.innerHTML = body;
    await createInertiaApp({
        ...appOptions,
        resolve: async (name, page) => {
            if (page) keepPageIconNodes(page.props);
            return loadPage(name);
        },
        setup: ({ el, App, props }) => {
            app = hydrate(PanelApp, { target: el!, props: { App, props }, context: providePanel() });
            markHydrated();
            onceTakenOver?.();
        },
    });
    await vi.waitFor(() => expect(whenLoaded()).toBeUndefined(), 10_000);
    await tick();
    for (const spy of spies) spy.mockRestore();
    return problems;
}

describe("the server's render of a page", () => {
    // First, while none of the parts has its code.
    it.each([
        [
            'a form whose tab holds a field that another shows',
            () => {
                const title = document.querySelector<HTMLInputElement>('input[name="title"]')!;
                title.value = 'Rust';
                title.dispatchEvent(new Event('input', { bubbles: true }));
            },
            () => expect(document.querySelector('input[name="slug"]')!.closest('[hidden]')).toBeNull(),
        ],
        [
            'cards whose rows share a menu',
            () => document.querySelector<HTMLElement>('main [role="checkbox"]')!.click(),
            () =>
                expect(document.querySelectorAll('main li [role="checkbox"][aria-checked="true"]')).not.toHaveLength(0),
        ],
        [
            'optimistic-actions.json a bulk action whose selected rows show its outcome at once',
            () => document.querySelector<HTMLElement>('tbody [role="checkbox"]')!.click(),
            () => expect(document.querySelector('main [role="region"]')).not.toBeNull(),
        ],
    ])('%s hydrates with its parts, so that what the user changes at once finds them', async (name, change, shows) => {
        const at = pages.findIndex(([candidate]) => candidate.endsWith(name));
        let arrive = () => {};
        code.arrives = new Promise((resolve) => (arrive = resolve));
        const hydrated = takeOver(rendered[at]!, () => {
            flushSync();
            change();
        });
        await vi.dynamicImportSettled();
        change();
        expect(app).toBeUndefined();
        arrive();
        expect(await hydrated).toEqual([]);
        await vi.waitFor(shows);
    });

    it.each(pages.map(([name], at) => [name, at] as const))('%s hydrates without a difference', async (_, at) => {
        const answer = rendered[at];
        expect(answer).not.toBeNull();
        expect(answer!.head.join('')).toContain('<title');
        expect(answer!.body).toContain('data-server-rendered="true"');
        expect((await takeOver(answer!)).join('|')).toBe('');
    });

    it('holds the rows of a list and the values of a form', () => {
        const bodyOf = (component: string) =>
            rendered[pages.findIndex(([, value]) => value.component === component)]!.body.split('</script>')[1];
        expect(bodyOf('Halogen/Activity/Index')).toContain('Rust in production');
        expect(bodyOf('Halogen/Resources/Edit')).toContain('<form');
    });

    it('is left to the browser for another build, a guest page and a page that fails', () => {
        expect(rendered.slice(pages.length)).toEqual([null, null, null]);
        expect(logged).toEqual([
            'halogen: the panel has changed since `halogen:ssr` ran, so the browser draws its pages.',
            expect.stringMatching(
                /^halogen: Halogen\/Resources\/Index failed to render on the server \(TypeError\)\. /,
            ),
        ]);
    });

    it("holds a chart's place and its data's toggle, and leaves its drawing to the browser", () => {
        const at = pages.findIndex(([name]) => name.startsWith('chart-widgets.json'));
        document.body.innerHTML = rendered[at]!.body;
        const widget = document.querySelector('[data-halogen-widget="posts-per-week"]')!;
        expect(widget.querySelector('[data-slot="skeleton"]')).not.toBeNull();
        expect(widget.textContent).toContain('Show the data');
    });

    it('takes no input until it has hydrated', async () => {
        const at = pages.findIndex(([name]) => name === 'the activity log');
        document.body.innerHTML = rendered[at]!.body;
        expect(document.querySelector('[data-halogen-page-header]')!.closest('[inert]')).not.toBeNull();
        await takeOver(rendered[at]!);
        // Svelte sets the property, which jsdom doesn't reflect to the attribute.
        const held = [...document.querySelectorAll<HTMLElement>('[inert]')].filter(
            (element) => element.inert !== false,
        );
        expect(held).toEqual([]);
    });
});
