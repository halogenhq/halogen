// @vitest-environment jsdom
import type {
    ActionsEndpoint,
    BulkActionNames,
    HalogenLayoutDetail,
    RecordAbilities,
    RecordActionStates,
    ResourceRecord,
    TableQuery,
} from '@halogenhq/core';
import {
    runCorpus,
    runElements,
    type CustomPageScene,
    type FormScene,
    type ListScene,
    type Scene,
} from '@halogenhq/conformance';
import { router } from '@inertiajs/react';
import { act, render } from '@testing-library/react';
import { Suspense, useState, type ReactNode } from 'react';
import { afterEach, beforeEach, vi } from 'vitest';
import pkg from '../package.json' with { type: 'json' };
import translations from '../../../crates/halogen/resources/lang/en.json';
import { actionsOf } from '@/components/actions/action-group-menu';
import { PageHeaderActions } from '@/components/actions/page-header-actions';
import { DataTable } from '@/components/data-table';
import { FormRenderer } from '@/components/form-renderer';
import { HostElement } from '@/components/host-element';
import { InfolistRenderer } from '@/components/infolist-renderer';
import { RelationManagerTable, managerProp } from '@/components/relation-managers/relation-manager-table';
import { RenderHook } from '@/components/render-hook';
import { Widgets } from '@/components/widgets/widget';
import AppLayout from '@/layouts/app-layout';
import { useFormStore } from '@/lib/form-store';
import type { LayoutProps } from '@/types';

/*
 * The React renderer's binding of `@halogenhq/conformance`: it mounts each scene of the schema corpus and of the
 * element cases with the components that the panel's pages render it with, on a page of the panel without a server.
 */

/** The props of the page that every scene renders on, which the components read through `usePage`. */
const page: { props: Record<string, unknown>; url: string } = { props: {}, url: '/admin' };

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    usePage: () => page,
    // `<WhenVisible>` loads its prop once it scrolls into view, which a page without a server never does.
    WhenVisible: ({ fallback }: { fallback: ReactNode }) => fallback,
    // The document's title is the app's, which a scene renders none of.
    Head: () => null,
    // A deferred prop shows once the page has it, which a scene gives it from the start.
    Deferred: ({ data, children, fallback }: { data: string; children: ReactNode; fallback: ReactNode }) =>
        page.props[data] === undefined ? fallback : children,
}));

beforeEach(() => {
    page.url = '/admin';
    page.props = {
        panel: {
            path: '/admin',
            locale: 'en',
            formattingLocale: 'en',
            timezone: 'UTC',
            brandName: 'The Forge',
            loginField: 'email',
            navigation: [],
            sidebar: {},
        },
        auth: { user: null },
        translations,
    };
    for (const visit of ['get', 'visit', 'reload', 'replace', 'prefetch'] as const) {
        vi.spyOn(router, visit).mockImplementation(() => {});
    }
});

afterEach(() => {
    vi.restoreAllMocks();
    vi.unstubAllGlobals();
});

async function mount(scene: Scene, container: HTMLElement) {
    // jsdom lays nothing out, so a chart measured through the setup's ResizeObserver would be drawn at no size: without
    // one, Recharts draws at its container's initial size, axis labels included.
    if ('widgets' in scene) vi.stubGlobal('ResizeObserver', undefined);
    let unmount = () => {};
    await act(async () => {
        ({ unmount } = render(<Page scene={scene} />, { container }));
    });
    return () => act(unmount);
}

runCorpus({ mount, lucide: pkg.dependencies['lucide-react'] });
runElements({ mount });

function Page({ scene }: { scene: Scene }) {
    if ('form' in scene) return <FormPage scene={scene} />;
    if ('infolist' in scene) {
        return (
            <InfolistRenderer
                infolist={scene.infolist}
                record={scene.record}
                entryUrls={scene.props?.entryUrls ?? {}}
            />
        );
    }
    if ('resource' in scene) return <ListPage scene={scene} />;
    if ('widgets' in scene) {
        for (const [name, data] of Object.entries(scene.data)) page.props[`widget:${name}`] = data;
        return <Widgets widgets={scene.widgets} />;
    }
    if ('renderHooks' in scene) {
        page.props.panel = { ...(page.props.panel as object), renderHooks: scene.renderHooks };
        return <RenderHook hook={scene.hook} />;
    }
    return <CustomPage scene={scene} />;
}

function FormPage({ scene }: { scene: FormScene }) {
    const { form, operation, record } = scene;
    // The page's own state that a form's component draws, as the profile's AI access.
    if (scene.props?.aiAccess) page.props.aiAccess = scene.props.aiAccess;
    const actions: ActionsEndpoint = {
        url: '/admin/posts/form-actions',
        action: 'create',
        states: scene.props?.formActions ?? {},
    };
    const store = useFormStore(
        form.components,
        operation,
        operation === 'create' ? undefined : record,
        undefined,
        scene.props?.live,
        actions,
    );
    const errors = scene.props?.errors;
    return (
        <FormRenderer
            store={errors ? { ...store, errors: { ...store.errors, ...errors } } : store}
            resourceUrl="/admin/posts"
            columns={form.columns}
            optionLabels={scene.props?.optionLabels}
            entryUrls={scene.props?.entryUrls}
            recordKey={operation === 'create' ? undefined : '1'}
            files={{ target: { resource: 'posts', record: operation === 'create' ? undefined : '1' } }}
            tableOfContents={form.tableOfContents}
        />
    );
}

/** The list page of the scene's resource, or a relation manager's table when it has header actions. */
function ListPage({ scene: { resource, records, props } }: { scene: ListScene }) {
    const key = (record: ResourceRecord) => String(record[resource.recordRouteKeyName]);
    const each = <T,>(value: (record: ResourceRecord) => T) =>
        Object.fromEntries(records.map((record) => [key(record), value(record)]));
    const can: RecordAbilities = each(() => ['view', 'update', 'delete']);
    const recordActions: RecordActionStates = each(() =>
        Object.fromEntries(actionsOf(resource.table.recordActions).map((action) => [action.name, {}])),
    );
    const bulkActions: BulkActionNames = each(() =>
        actionsOf(resource.table.toolbarActions)
            .filter((action) => !action.isResourceAction)
            .map((action) => action.name),
    );
    const toolbarStates = Object.fromEntries(
        actionsOf(resource.table.toolbarActions)
            .filter((action) => action.isResourceAction)
            .map((action) => [action.name, {}]),
    );
    const query: TableQuery = {
        search: null,
        searchColumns: {},
        sort: [],
        group: null,
        page: 1,
        cursor: null,
        perPage: resource.table.defaultPaginationPageOption || 10,
        filters: {},
        ...props?.query,
    };
    const paginator = {
        current_page: 1,
        last_page: 1,
        per_page: query.perPage ?? 10,
        total: records.length,
        from: records.length ? 1 : null,
        to: records.length || null,
        links: [],
        ...props?.paginator,
        data: records,
    };
    page.props.savedViews = props?.savedViews ?? null;
    if (resource.table.headerActions.length > 0) {
        page.props[managerProp('posts')] = {
            resource,
            optionLabels: {},
            records: paginator,
            can,
            recordActions,
            query,
        };
        return (
            <RelationManagerTable
                name="posts"
                owner={{ ...resource, slug: 'staff' }}
                record={{ id: 1, name: 'Ada Lovelace' }}
                readOnly={false}
            />
        );
    }
    return (
        <DataTable
            resource={resource}
            records={paginator}
            can={can}
            recordActions={recordActions}
            bulkActions={bulkActions}
            toolbarStates={toolbarStates}
            query={query}
            groups={props?.groups}
            tabCounts={props?.tabCounts}
            searchCapped={props?.searchCapped}
        />
    );
}

/**
 * A custom element's page in the panel's layout, under the header actions from its props, which takes its title from
 * the element's `halogen-layout`.
 */
function CustomPage({ scene: { page: custom } }: { scene: CustomPageScene }) {
    page.url = custom.url;
    const { title, maxContentWidth, headerActions, props } = custom.props;
    const [layout, setLayout] = useState<LayoutProps>({
        title,
        maxContentWidth,
        actions: headerActions.length ? <PageHeaderActions actions={headerActions} /> : undefined,
    });
    return (
        <AppLayout {...layout}>
            <Suspense>
                <HostElement
                    name={custom.component}
                    props={{ title, maxContentWidth, props }}
                    onLayout={(detail: HalogenLayoutDetail) => setLayout((current) => ({ ...current, ...detail }))}
                />
            </Suspense>
        </AppLayout>
    );
}
