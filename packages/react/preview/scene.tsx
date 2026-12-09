import type {
    ActionsEndpoint,
    BulkActionNames,
    HalogenLayoutDetail,
    RecordAbilities,
    RecordActionStates,
    ResourceRecord,
    TableQuery,
} from '@halogenhq/core';
import type { CustomPageScene, FormScene, ListScene, Scene } from '@halogenhq/conformance';
import { Suspense, useState } from 'react';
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
 * A scene of `@halogenhq/conformance`, drawn with the components that the panel's pages draw it with, on a page of the
 * panel without a server: the renderer's binding of the conformance suites mounts it, and so does the docs' preview
 * frame, which draws the scene that a docs page's sample emits.
 */

/** The Inertia page that a scene renders on, whose props the components read through `usePage`. */
export type ScenePage = { url: string; props: Record<string, unknown> };

/**
 * The page of the panel at `/admin`, in `en`, with Halogen's `en` catalog, and what `scene` adds to its props: a
 * dashboard's widget data, a list's saved views and a relation manager's records, a form's AI access, the render hook's
 * components, or the custom page's URL.
 */
export function scenePage(scene: Scene): ScenePage {
    const panel = {
        path: '/admin',
        locale: 'en',
        formattingLocale: 'en',
        timezone: 'UTC',
        brandName: 'The Forge',
        loginField: 'email',
        navigation: [],
        sidebar: {},
    };
    const page: ScenePage = { url: '/admin', props: { panel, auth: { user: null }, translations } };
    if ('form' in scene && scene.props?.aiAccess) page.props.aiAccess = scene.props.aiAccess;
    if ('resource' in scene) {
        page.props.savedViews = scene.props?.savedViews ?? null;
        if (scene.resource.table.headerActions.length > 0) page.props[managerProp('posts')] = listProps(scene).manager;
    }
    if ('widgets' in scene) {
        for (const [name, data] of Object.entries(scene.data)) page.props[`widget:${name}`] = data;
    }
    if ('renderHooks' in scene) page.props.panel = { ...panel, renderHooks: scene.renderHooks };
    if ('page' in scene) page.url = scene.page.url;
    return page;
}

/** Draws `scene` on the page that `scenePage` gives it. */
export function SceneView({ scene }: { scene: Scene }) {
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
    if ('widgets' in scene) return <Widgets widgets={scene.widgets} />;
    if ('renderHooks' in scene) return <RenderHook hook={scene.hook} />;
    return <CustomPage scene={scene} />;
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

/**
 * What a list page over the scene's records holds, each of which allows everything: every ability, every record action
 * and every bulk action, and the user may run each of the toolbar's actions that run on no record.
 */
function listProps({ resource, records, props }: ListScene) {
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
    const manager = { resource, optionLabels: {}, records: paginator, can, recordActions, query };
    return { can, recordActions, bulkActions, toolbarStates, query, paginator, manager };
}

/** The list page of the scene's resource, or a relation manager's table when it has header actions. */
function ListPage({ scene }: { scene: ListScene }) {
    const { resource, props } = scene;
    const { can, recordActions, bulkActions, toolbarStates, query, paginator } = listProps(scene);
    if (resource.table.headerActions.length > 0) {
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
