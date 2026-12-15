import {
    recordTitle,
    recordUrl,
    type ActionsEndpoint,
    type ActionView,
    type BulkActionNames,
    type EntryAction,
    type HalogenLayoutDetail,
    type RecordAbilities,
    type RecordActionStates,
    type ResourceRecord,
    type TableQuery,
} from '@halogenhq/core';
import {
    isScene,
    sceneKind,
    type ActionScene,
    type CustomPageScene,
    type FormScene,
    type ListScene,
    type MenuScene,
    type NotificationScene,
    type ResourcePageScene,
    type Scene,
} from '@halogenhq/conformance/scene';
import { usePage } from '@inertiajs/react';
import { useEffect, useEffectEvent, useRef, useState, type ComponentType } from 'react';
import { Loading, Suspense } from '@/components/suspense';
import translations from '@halogenhq/core/lang/en.json';
import { withLazyStates } from '@halogenhq/core/table';
import { actionsOf } from '@/components/actions/action-group-menu';
import { useActionRunner } from '@/components/actions/action-runner';
import { ActionTrigger } from '@/components/actions/action-trigger';
import { HeaderActionBar, useResourceActions } from '@/components/actions/header-actions';
import { PageHeaderActions } from '@/components/actions/page-header-actions';
import { recordActionRun } from '@/components/actions/record-actions';
import { DataTable } from '@/components/table/data-table';
import { FormRenderer } from '@/components/form/form-renderer';
import { HostElement } from '@/components/host-element';
import { InfolistRenderer } from '@/components/infolist-renderer';
import { NavUser } from '@/components/shell/nav-user';
import { RelationManagerTable, managerProp } from '@/components/relation-managers/relation-manager-table';
import { RenderHook } from '@/components/render-hook';
import { TenantMenu } from '@/components/shell/tenant-menu';
import { Toaster, toaster } from '@/components/toaster';
import { SidebarProvider } from '@/components/ui/sidebar';
import { Widgets } from '@/components/widgets/widget';
import { useFormStore } from '@/hooks/use-form-store';
import AppLayout from '@/layouts/app-layout';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';
import DashboardPage from '@/pages/Dashboard';
import Create from '@/pages/Resources/Create';
import Edit from '@/pages/Resources/Edit';
import Index from '@/pages/Resources/Index';
import View from '@/pages/Resources/View';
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
 * dashboard's widget data, a list's saved views and a relation manager's records, a form's AI access, the render
 * hooks' components, the custom page's URL, a resource page's own props, a dashboard's page at its URL with no filter
 * applied, or the logged-in user with their menu, or their tenant with its menu. An action's modal, a resource's whole
 * page and a dashboard's page show without the panel's navigation and top bar, which the scene doesn't hold.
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
    if (['action', 'resourcePage', 'dashboard'].includes(sceneKind(scene))) {
        page.props.panel = { ...panel, withoutNavigation: true, withoutTopbar: true, sidebar: { collapsible: 'none' } };
    }
    if (isScene(scene, 'form') && scene.props?.aiAccess) page.props.aiAccess = scene.props.aiAccess;
    if (isScene(scene, 'resourcePage')) {
        page.url = `/admin/${scene.resource.slug}`;
        Object.assign(page.props, resourcePageProps(scene));
    }
    if (isScene(scene, 'list')) {
        page.props.savedViews = scene.props?.savedViews ?? null;
        if (scene.resource.table.headerActions.length > 0) page.props[managerProp('posts')] = listProps(scene).manager;
    }
    if (isScene(scene, 'dashboard')) {
        page.url = scene.dashboard.url;
        Object.assign(page.props, { dashboard: scene.dashboard, filters: {}, filterErrors: {}, optionLabels: null });
    }
    if (isScene(scene, 'widgets') || isScene(scene, 'dashboard')) {
        for (const [name, data] of Object.entries(scene.data)) page.props[`widget:${name}`] = data;
    }
    if (isScene(scene, 'menu')) Object.assign(page.props, menuProps(scene, page.props.panel as typeof panel));
    const renderHooks = isScene(scene, 'renderHook') ? scene.renderHooks : 'props' in scene && scene.props?.renderHooks;
    if (renderHooks) page.props.panel = { ...(page.props.panel as typeof panel), renderHooks };
    if (isScene(scene, 'customPage')) page.url = scene.page.url;
    return page;
}

// Drawn as the View page draws an entry's or a section's action, with no server to run it on.
function shownAction(view?: ActionView) {
    return ({ action, state }: EntryAction) =>
        state && (
            <ActionTrigger
                action={action}
                state={state}
                view={view ?? (action.icon ? 'iconButton' : 'link')}
                running={false}
                onRun={() => {}}
            />
        );
}

/** Draws `scene` on the page that `scenePage` gives it. */
export function SceneView({ scene }: { scene: Scene }) {
    if (isScene(scene, 'notification')) return <Toasts scene={scene} />;
    if (isScene(scene, 'menu')) return <Menu scene={scene} />;
    if (isScene(scene, 'action')) return <ActionPage scene={scene} />;
    if (isScene(scene, 'resourcePage')) return <ResourcePage scene={scene} />;
    if (isScene(scene, 'form')) return <FormPage scene={scene} />;
    if (isScene(scene, 'infolist')) {
        return (
            <InfolistRenderer
                infolist={scene.infolist}
                record={scene.record}
                entryUrls={scene.props?.entryUrls ?? {}}
                renderSuffixAction={shownAction()}
                renderHeaderAction={shownAction('button')}
            />
        );
    }
    if (isScene(scene, 'list')) return <ListPage scene={scene} />;
    if (isScene(scene, 'widgets')) return <Widgets widgets={scene.widgets} />;
    if (isScene(scene, 'dashboard')) return <DashboardView />;
    if (isScene(scene, 'renderHook')) return <RenderHook hook={scene.hook} />;
    return <CustomPage scene={scene} />;
}

/** The logged-in user with their menu, which holds a group of links, or their tenant with its menu, of one item. */
function menuProps(scene: MenuScene, panel: Record<string, unknown>): Record<string, unknown> {
    const user = { id: 1, name: 'Ada Lovelace', email: 'ada@example.com', avatarUrl: null };
    if (scene.menu === 'user') {
        return {
            auth: { user },
            panel: {
                ...panel,
                userMenu: { position: 'topbar', groups: [[{ label: 'Profile', url: '/admin/profile' }]] },
            },
        };
    }
    const menu = { withoutSwitcher: true, items: [{ label: 'Masthead', url: '/admin/forge/masthead' }] };
    return { auth: { user }, panel: { ...panel, tenant: { name: 'The Forge', url: '/admin/forge', menu } } };
}

/** The user menu or the tenant menu, where the top bar places it. */
function Menu({ scene }: { scene: MenuScene }) {
    return (
        <SidebarProvider>
            {scene.menu === 'user' ? <NavUser placement="topbar" /> : <TenantMenu placement="topbar" />}
        </SidebarProvider>
    );
}

function FormPage({ scene }: { scene: FormScene }) {
    const { form, operation, record } = scene;
    const actions: ActionsEndpoint = {
        url: '/admin/posts/form-actions',
        action: 'create',
        states: scene.props?.formActions ?? {},
    };
    const store = useFormStore({
        components: form.components,
        operation,
        record: operation === 'create' ? undefined : record,
        live: scene.props?.live,
        actions,
    });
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
            .filter((action) => !action.resourceAction)
            .map((action) => action.name),
    );
    const toolbarStates = Object.fromEntries(
        actionsOf(resource.table.toolbarActions)
            .filter((action) => action.resourceAction)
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
            records={withLazyStates(paginator, props?.lazyStates, resource.recordRouteKeyName)}
            can={can}
            recordActions={recordActions}
            bulkActions={bulkActions}
            toolbarStates={toolbarStates}
            query={query}
            groups={props?.groups}
            summaries={props?.summaries}
            tabCounts={props?.tabCounts}
            searchCapped={props?.searchCapped}
        />
    );
}

/**
 * A custom element's page in the panel's layout, under the header actions from its props, each of which the user may
 * run, which takes its title from the element's `halogen-layout`.
 */
function CustomPage({ scene: { page: custom } }: { scene: CustomPageScene }) {
    const { title, maxContentWidth, headerActions, props } = custom.props;
    const states = Object.fromEntries(actionsOf(headerActions).map((action) => [action.name, {}]));
    const [layout, setLayout] = useState<LayoutProps>({
        title,
        maxContentWidth,
        actions: headerActions.length ? <PageHeaderActions actions={headerActions} states={states} /> : undefined,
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

/**
 * The header of the scene's record page, or of its resource's list, with its actions, just after a click on the
 * trigger of `open`: its modal opens as the trigger's click opens it. The page grows to hold the modal, which the
 * document's height wouldn't count, as a dialog sits over the page rather than in its flow.
 */
function ActionPage({ scene: { actions, open, resource, record } }: { scene: ActionScene }) {
    const t = useTranslator();
    const base = `/admin/${resource.slug}`;
    const runner = useActionRunner({
        slug: resource.slug,
        resourceUrl: base,
        uploads: { resource: resource.slug },
    });
    const resourceActions = useResourceActions(resource, runner);
    const states = Object.fromEntries(actionsOf(actions).map((action) => [action.name, {}]));
    const recordRun =
        record &&
        recordActionRun(
            {
                items: actions,
                states,
                resource,
                record,
                recordUrl: recordUrl(base, resource, record),
                resourceUrl: base,
                runner,
            },
            t,
        ).run;
    const run = recordRun ?? resourceActions.run;
    const [height, setHeight] = useState(0);
    const openModal = useEffectEvent(() => {
        const action = actionsOf(actions).find((action) => action.name === open);
        if (action) run(action, null);
    });
    useEffect(() => openModal(), []);
    useEffect(() => {
        const observer = new MutationObserver(() => {
            const modal = document.querySelector<HTMLElement>('[role="dialog"], [role="alertdialog"]');
            if (modal) setHeight(modal.scrollHeight);
        });
        observer.observe(document.body, { childList: true, subtree: true });
        return () => observer.disconnect();
    }, []);
    const title = record ? recordTitle(resource, record) : resource.navigationLabel;
    return (
        <div style={{ minHeight: height ? height + 96 : undefined }}>
            <AppLayout
                title={title}
                breadcrumbs={record ? [{ title: resource.navigationLabel, href: base }, { title }] : undefined}
                actions={<HeaderActionBar items={actions} states={states} run={run} choice="auto" />}
            >
                {runner.modal}
                {resourceActions.dialog}
            </AppLayout>
        </div>
    );
}

/** The pages of a resource, by the page a `ResourcePageScene` shows. */
const RESOURCE_PAGES = { index: Index, create: Create, edit: Edit, view: View } as unknown as Record<
    ResourcePageScene['resourcePage'],
    ComponentType<Record<string, unknown>> & { layout: (props: never) => LayoutProps }
>;

/**
 * The props of a resource page over the scene's records, each of which allows everything, as the list's do (see
 * `listProps`): no widgets, relation managers or sub-navigation, which the scene doesn't hold.
 */
function resourcePageProps(scene: ResourcePageScene): Record<string, unknown> {
    const { resource, headerActions, props } = scene;
    const actionStates = Object.fromEntries(actionsOf(headerActions).map((action) => [action.name, {}]));
    const formActions = props?.formActions ?? {};
    const shared = { resource, headerActions, actionStates, headerWidgets: [], footerWidgets: [], subNavigation: [] };
    const record = { optionLabels: props?.optionLabels ?? {}, fileUrls: {}, entryUrls: props?.entryUrls ?? {} };
    switch (scene.resourcePage) {
        case 'index': {
            const list = listProps({ resource, records: scene.records ?? [], props });
            return {
                ...shared,
                records: list.paginator,
                can: list.can,
                recordActions: list.recordActions,
                bulkActions: list.bulkActions,
                query: list.query,
                groups: props?.groups,
                summaries: props?.summaries,
                lazyStates: props?.lazyStates,
                tabCounts: props?.tabCounts,
                savedViews: props?.savedViews ?? null,
                canCreate: true,
                simple: scene.simple ?? false,
            };
        }
        case 'create':
            return { ...shared, optionLabels: record.optionLabels, formActions };
        default:
            return { ...shared, ...record, record: scene.record, formActions, canView: true, relationManagers: [] };
    }
}

/** A resource's whole page in the panel's layout, which takes its header from the page's own `layout`. */
function ResourcePage({ scene }: { scene: ResourcePageScene }) {
    const props = usePage().props as unknown as Record<string, unknown>;
    const Page = RESOURCE_PAGES[scene.resourcePage];
    return (
        <AppLayout {...Page.layout(props as never)}>
            <Page {...props} />
        </AppLayout>
    );
}

/** A dashboard's page in the panel's layout, which takes its title and header from the page's own `layout`. */
function DashboardView() {
    const props = usePage().props as unknown as Parameters<typeof DashboardPage.layout>[0];
    return (
        <AppLayout {...DashboardPage.layout(props)}>
            <DashboardPage {...props} />
        </AppLayout>
    );
}

/** The gap between a toast and the edge of the window, `bottom-4` and `top-4` in the toaster's region. */
const TOAST_INSET = 16;

/**
 * The scene's toasts, as the page shows those that its flash carries, where the panel places them, over a box as tall
 * as their stack: the toaster's region is fixed to the window, which is the frame, as tall as what it draws. A preview
 * shows a toast at rest, so each stays until the reader closes it. The scene counts as loading until `toast()` has added
 * every toast, which waits for the code that draws its icon and actions.
 *
 * The box takes a toast's height at rest from its content's own height, rather than from its box, which grows to that
 * height as it enters, and follows it whenever it changes size, such as when the frame's width or a font that loads
 * wraps the toasts' text anew: a `ResizeObserver` watches the parts of each toast's content, which keep their own size
 * where the content fills the toast's box, from the moment the toaster adds them.
 */
function Toasts({ scene: { toasts } }: { scene: NotificationScene }) {
    const box = useRef<HTMLDivElement>(null);
    const [height, setHeight] = useState(0);
    const [added, setAdded] = useState(false);
    const addToasts = useEffectEvent(() =>
        Promise.all(toasts.map((notification) => toast({ ...notification, duration: 'persistent' }))),
    );
    useEffect(() => {
        void addToasts().then(() => setAdded(true));
        return () => toaster.dismiss();
    }, []);
    useEffect(() => {
        const stack = box.current!;
        // An observer reports a part as soon as it watches it, when the part changes size, and once it leaves the page.
        const resizes = new ResizeObserver(() => {
            const shown = [...stack.querySelectorAll<HTMLElement>('[data-slot="toast-content"]')];
            const tallest = Math.max(0, ...shown.map((content) => content.scrollHeight));
            setHeight(tallest && tallest + (shown.length - 1) * 12 + 2 * TOAST_INSET);
        });
        const parts = new MutationObserver(() => {
            for (const part of stack.querySelectorAll('[data-slot="toast-content"] > *')) resizes.observe(part);
        });
        parts.observe(stack, { childList: true, subtree: true });
        return () => {
            parts.disconnect();
            resizes.disconnect();
        };
    }, []);
    return (
        <div ref={box} style={{ height }}>
            <Toaster />
            {!added && <Loading />}
        </div>
    );
}
