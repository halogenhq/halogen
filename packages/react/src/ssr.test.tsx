// @vitest-environment jsdom
// The server renders without an address, so the browser's is another than the one that it stands for (`pageAddress`).
// @vitest-environment-options { "url": "http://panel.test/" }
import { isScene, type CorpusCase, type ResourcePageScene, type Scene } from '@halogenhq/conformance';
import { iconNode, keepPageIconNodes, type Resource, managerProp } from '@halogenhq/core';
import messages from '@halogenhq/core/lang/en.json';
import { http, type InertiaAppSSRResponse, type Page } from '@inertiajs/core';
import { createInertiaApp } from '@inertiajs/react';
import { act, waitFor } from '@testing-library/react';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { StrictMode } from 'react';
import { hydrateRoot, type Root } from 'react-dom/client';
import { afterAll, afterEach, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';
import { whenLoaded } from '@/components/suspense';
import { appOptions, loadPage } from '@/lib/panel-app';
import { scenePage } from '@halogenhq/conformance/scene';

vi.unmock('@inertiajs/react');
vi.unmock('@/lib/panel-context');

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

const pages: [string, Page][] = [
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
let root: Root | undefined;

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
    const chunks = import.meta.glob(['./components/**/*.tsx', '!**/*.test.tsx']);
    await Promise.all(Object.values(chunks).map((load) => load()));
}, 180_000);

afterAll(() => rmSync(directory, { recursive: true }));

beforeEach(() => {
    // What a page asks for once it shows never answers here.
    http.setClient({ request: () => new Promise(() => {}) });
});

afterEach(async () => {
    await act(() => root?.unmount());
    root = undefined;
    document.body.replaceChildren();
    localStorage.clear();
    vi.restoreAllMocks();
});

// Takes the server's markup over as Inertia does, and answers what React found to differ.
async function hydrate({ body }: InertiaAppSSRResponse) {
    const problems: unknown[] = [];
    const report = vi.spyOn(console, 'error').mockImplementation((...values: unknown[]) => {
        if (values.some((value) => /hydrat|server rendered/i.test(String(value)))) problems.push(values.join('\n'));
    });
    document.body.innerHTML = body;
    const { withApp, title, defaults } = appOptions;
    await act(async () => {
        await createInertiaApp({
            title,
            defaults,
            resolve: (name, page) => {
                if (page) keepPageIconNodes(page.props);
                return loadPage(name);
            },
            setup: ({ el, App, props }) => {
                const app = withApp(
                    <StrictMode>
                        <App {...props} />
                    </StrictMode>,
                );
                root = hydrateRoot(el!, app, { onRecoverableError: (error) => problems.push(error) });
            },
        });
    });
    await waitFor(() => expect(whenLoaded()).toBeUndefined());
    report.mockRestore();
    return problems;
}

describe("the server's render of a page", () => {
    it.each(pages.map(([name], at) => [name, at] as const))('%s hydrates without a difference', async (_, at) => {
        const answer = rendered[at];
        expect(answer).not.toBeNull();
        expect(answer!.head.join('')).toContain('<title');
        expect(answer!.body).toContain('data-server-rendered="true"');
        expect(await hydrate(answer!)).toEqual([]);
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

    it('names the lazy parts that it drew, whose code the browser loads before it takes the page over', async () => {
        const at = pages.findIndex(([name]) => name.startsWith('select.json'));
        document.body.innerHTML = rendered[at]!.body;
        expect(JSON.parse(document.getElementById('halogen-parts')!.textContent!)).toContain('SelectField');
        await hydrate(rendered[at]!);
        expect(document.getElementById('halogen-parts')).toBeNull();
    });

    it("holds a chart's place and its data's toggle, and leaves its drawing to the browser", () => {
        const at = pages.findIndex(([name]) => name.startsWith('chart-widgets.json'));
        document.body.innerHTML = rendered[at]!.body;
        const widget = document.querySelector('[data-halogen-widget="posts-per-week"]')!;
        expect(widget.querySelector('[data-slot="skeleton"]')).not.toBeNull();
        expect(widget.textContent).toContain('Show the data');
        const parts = JSON.parse(document.getElementById('halogen-parts')!.textContent!);
        expect(parts).toContain('ChartWidget');
        expect(parts).not.toContain('ChartDrawing');
    });

    it('takes no input until it has hydrated', async () => {
        const at = pages.findIndex(([name]) => name === 'the activity log');
        document.body.innerHTML = rendered[at]!.body;
        expect(document.querySelector('[data-halogen-page-header]')!.closest('[inert]')).not.toBeNull();
        await hydrate(rendered[at]!);
        expect(document.querySelector('[inert]')).toBeNull();
    });
});
