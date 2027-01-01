import {
    managerProp,
    registerCatalog,
    type ActionItem,
    type BulkActionNames,
    type PageComponent,
    type RecordAbilities,
    type RecordActionState,
    type RecordActionStates,
    type ResourceRecord,
    type TableQuery,
} from '@halogenhq/core';
import { actionsOf } from '@halogenhq/core/action-run';
import messages from '@halogenhq/core/lang/en.json';
import type { ListScene, MenuScene, ResourcePageScene, Scene } from './case.gen';
import { isScene, sceneKind } from './scene-kind';

const catalogUrl = '/admin/lang/en.js';

const RESOURCE_PAGES: Record<ResourcePageScene['resourcePage'], PageComponent> = {
    index: 'Halogen/Resources/Index',
    create: 'Halogen/Resources/Create',
    edit: 'Halogen/Resources/Edit',
    view: 'Halogen/Resources/View',
};

// The page that a binding gives its components, which read it through Inertia's `usePage`.
export type ScenePage = {
    component: string;
    url: string;
    props: Record<string, unknown>;
    flash: Record<string, unknown>;
};

// The panel at `/admin`, in `en`, with what `scene` adds to its props. An action's modal and a whole page show without the
// panel's navigation and top bar, which the scene doesn't hold.
export function scenePage(scene: Scene): ScenePage {
    registerCatalog(catalogUrl, messages);
    const panel = {
        path: '/admin',
        locale: 'en',
        catalogUrl,
        formattingLocale: 'en',
        timezone: 'UTC',
        brandName: 'The Forge',
        loginField: 'email',
        navigation: [],
        sidebar: {},
    };
    const page: ScenePage = {
        component: 'Halogen/Dashboard',
        url: '/admin',
        props: { errors: {}, panel, auth: { user: null } },
        flash: {},
    };
    if (['action', 'resourcePage', 'dashboard', 'page'].includes(sceneKind(scene))) {
        page.props.panel = {
            ...panel,
            withoutNavigation: true,
            withoutTopbar: true,
            sidebar: { collapsible: 'none' },
        };
    }
    if (isScene(scene, 'form') && scene.props?.aiAccess) page.props.aiAccess = scene.props.aiAccess;
    if (isScene(scene, 'resourcePage')) {
        page.component = RESOURCE_PAGES[scene.resourcePage];
        page.url = `/admin/${scene.resource.slug}`;
        Object.assign(page.props, resourcePageProps(scene));
    }
    if (isScene(scene, 'list') && scene.resource.table.headerActions.length > 0) {
        page.props[managerProp('posts')] = listProps(scene).manager;
    }
    if (isScene(scene, 'dashboard')) {
        page.url = scene.dashboard.url;
        Object.assign(page.props, {
            dashboard: scene.dashboard,
            actionStates: allowed(scene.dashboard.headerActions ?? []),
            filters: {},
            filterErrors: {},
            optionLabels: null,
        });
    }
    if (isScene(scene, 'widgets') || isScene(scene, 'dashboard')) {
        for (const [name, data] of Object.entries(scene.data)) page.props[`widget:${name}`] = data;
    }
    if (isScene(scene, 'menu')) Object.assign(page.props, menuProps(scene, panel));
    const renderHooks = isScene(scene, 'renderHook') ? scene.renderHooks : 'props' in scene && scene.props?.renderHooks;
    if (renderHooks) page.props.panel = { ...(page.props.panel as typeof panel), renderHooks };
    if (isScene(scene, 'customPage')) Object.assign(page, { component: scene.page.component, url: scene.page.url });
    if (isScene(scene, 'page')) {
        page.component = scene.component;
        page.url = scene.address ?? page.url;
    }
    if ('props' in scene && scene.props?.page) {
        const { panel: over, flash, ...props } = scene.props.page;
        Object.assign(page.flash, flash);
        // The address of any other scene's page, which has no prop of that name.
        if (!isScene(scene, 'page') && typeof props.url === 'string') {
            page.url = props.url;
            delete props.url;
        }
        Object.assign(page.props, props, { panel: { ...(page.props.panel as object), ...(over as object) } });
    }
    return page;
}

// What each action is for a user who may run it.
export function allowed(items: ActionItem[]): Record<string, RecordActionState> {
    return Object.fromEntries(actionsOf(items).map((action) => [action.name, {}]));
}

// Every ability and every action is allowed.
export function listProps({ resource, records, props }: ListScene) {
    const key = (record: ResourceRecord) => String(record[resource.recordRouteKeyName]);
    const each = <T>(value: (record: ResourceRecord) => T) =>
        Object.fromEntries(records.map((record) => [key(record), value(record)]));
    const can: RecordAbilities = each(() => ['view', 'update', 'delete']);
    const recordActions: RecordActionStates = each(() => allowed(resource.table.recordActions));
    const toolbar = actionsOf(resource.table.toolbarActions);
    const bulkActions: BulkActionNames = each(() =>
        toolbar.filter((action) => !action.resourceAction).map((action) => action.name),
    );
    const toolbarStates = allowed(toolbar.filter((action) => action.resourceAction));
    const query: TableQuery = {
        search: null,
        searchColumns: {},
        sort: [],
        group: null,
        page: 1,
        cursor: null,
        perPage: resource.table.defaultPaginationPageOption || 10,
        filters: {},
        tab: null,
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
        path: '/admin/posts',
        first_page_url: '/admin/posts?page=1',
        last_page_url: '/admin/posts?page=1',
        next_page_url: null,
        prev_page_url: null,
        ...props?.paginator,
        data: records,
    };
    const manager = { resource, optionLabels: {}, records: paginator, can, recordActions, bulkActions, query };
    return { can, recordActions, bulkActions, toolbarStates, query, paginator, manager };
}

function menuProps({ menu }: MenuScene, panel: object): Record<string, unknown> {
    const auth = { user: { id: 1, name: 'Ada Lovelace', email: 'ada@example.com', avatarUrl: null } };
    if (menu === 'user') {
        const userMenu = { position: 'topbar', groups: [[{ label: 'Profile', url: '/admin/profile' }]] };
        return { auth, panel: { ...panel, userMenu } };
    }
    const items = [{ label: 'Masthead', url: '/admin/forge/masthead' }];
    const tenant = { name: 'The Forge', url: '/admin/forge', menu: { withoutSwitcher: true, items } };
    return { auth, panel: { ...panel, tenant } };
}

function resourcePageProps(scene: ResourcePageScene): Record<string, unknown> {
    const { resource, headerActions, props } = scene;
    const formActions = props?.formActions ?? {};
    const optionLabels = props?.optionLabels ?? {};
    const shared = {
        resource,
        headerActions,
        actionStates: allowed(headerActions),
        headerWidgets: [],
        footerWidgets: [],
        subNavigation: [],
    };
    if (scene.resourcePage === 'create') return { ...shared, optionLabels, formActions };
    if (scene.resourcePage === 'index') {
        const { paginator, can, recordActions, bulkActions, query } = listProps({
            resource,
            records: scene.records ?? [],
            props,
        });
        return {
            ...shared,
            records: paginator,
            can,
            recordActions,
            bulkActions,
            query,
            groups: props?.groups,
            boardColumns: props?.boardColumns,
            plannerRows: props?.plannerRows,
            recordParents: props?.recordParents,
            pageSummaries: props?.pageSummaries ?? null,
            allSummaries: props?.allSummaries ?? null,
            filterIndicators: props?.filterIndicators,
            lazyStates: props?.lazyStates,
            tabCounts: props?.tabCounts,
            savedViews: props?.savedViews ?? null,
            canCreate: true,
            simple: scene.simple ?? false,
        };
    }
    return {
        ...shared,
        optionLabels,
        fileUrls: props?.fileUrls ?? {},
        downloadUrls: props?.downloadUrls ?? {},
        fileDetails: props?.fileDetails,
        entryUrls: props?.entryUrls ?? {},
        record: scene.record,
        formActions,
        canView: true,
        relationManagers: [],
    };
}
