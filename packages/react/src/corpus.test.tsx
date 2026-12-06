// @vitest-environment jsdom
import type {
    ActionsEndpoint,
    BulkActionNames,
    RecordAbilities,
    RecordActionStates,
    ResourceRecord,
    TableQuery,
} from '@halogenhq/core';
import { runCorpus, type FormScene, type ListScene, type Scene } from '@halogenhq/conformance';
import { router } from '@inertiajs/react';
import { act, render } from '@testing-library/react';
import type { ReactNode } from 'react';
import { afterEach, beforeEach, vi } from 'vitest';
import pkg from '../package.json' with { type: 'json' };
import translations from '../../../crates/halogen/resources/lang/en.json';
import { actionsOf } from '@/components/actions/action-group-menu';
import { DataTable } from '@/components/data-table';
import { FormRenderer } from '@/components/form-renderer';
import { InfolistRenderer } from '@/components/infolist-renderer';
import { RelationManagerTable, managerProp } from '@/components/relation-managers/relation-manager-table';
import { useFormStore } from '@/lib/form-store';

/*
 * The React renderer's binding of `@halogenhq/conformance`: it mounts each scene of the schema corpus with the
 * components that the panel's pages render it with, on a page of the panel without a server.
 */

/** The props of the page that every scene renders on, which the components read through `usePage`. */
const page: { props: Record<string, unknown> } = { props: {} };

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    usePage: () => page,
    // `<WhenVisible>` loads its prop once it scrolls into view, which a page without a server never does.
    WhenVisible: ({ fallback }: { fallback: ReactNode }) => fallback,
}));

beforeEach(() => {
    page.props = {
        panel: { path: '/admin', locale: 'en', brandName: 'The Forge' },
        auth: { user: null },
        translations,
    };
    for (const visit of ['get', 'visit', 'reload', 'replace', 'prefetch'] as const) {
        vi.spyOn(router, visit).mockImplementation(() => {});
    }
});

afterEach(() => {
    vi.restoreAllMocks();
});

async function mount(scene: Scene, container: HTMLElement) {
    let unmount = () => {};
    await act(async () => {
        ({ unmount } = render(<Page scene={scene} />, { container }));
    });
    return () => act(unmount);
}

runCorpus({ mount, lucide: pkg.dependencies['lucide-react'] });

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
    return <ListPage scene={scene} />;
}

function FormPage({ scene }: { scene: FormScene }) {
    const { form, operation, record } = scene;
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
        undefined,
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
            files={{ resource: 'posts' }}
        />
    );
}

/** The list page of the scene's resource, or a relation manager's table when it has header actions. */
function ListPage({ scene: { resource, records } }: { scene: ListScene }) {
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
        sort: null,
        descending: false,
        page: 1,
        cursor: null,
        perPage: resource.table.defaultPaginationPageOption || 10,
        filters: {},
    };
    const paginator = {
        data: records,
        current_page: 1,
        last_page: 1,
        per_page: query.perPage ?? 10,
        total: records.length,
        from: records.length ? 1 : null,
        to: records.length || null,
        links: [],
    };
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
        />
    );
}
