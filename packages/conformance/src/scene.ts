import type {
    ActionItem,
    AiAccessState,
    Dashboard,
    Form,
    Infolist,
    LiveEndpoint,
    Notification,
    Operation,
    OptionLabels,
    Paginator,
    RecordActionState,
    RecordGroup,
    RenderHook,
    RenderHookComponent,
    Resource,
    ResourceRecord,
    SavedViews,
    TableQuery,
    TableSummaries,
    Widget,
    Width,
} from '@halogenhq/core';
import type { LazyStates } from '@halogenhq/core/table';

/**
 * The page's props beside a form's, an infolist's or a list's schema: the entries' URLs, the labels of the options
 * that a select shows, the errors of a failed save, what the form's actions that run on the server are for the user,
 * and the endpoint that a live field sends the form's state to; for a list, what its query applies over the first
 * page and the page size, the groups of its records, the summaries of its columns, the values of its lazy columns by
 * route key, how many records each tab with a
 * badge keeps, the numbered page that its records are, as Laravel for Rust's `Paginator` sends it without its `data`,
 * when they aren't all the records on one page, whether its search engine found more records than the list reads,
 * and the user's saved views of it with whether they may share theirs; for a form that places the user's AI access,
 * its state; and the render hooks' components that the panel shares, which render in the places of the parts that
 * the scene draws.
 */
export type SceneProps = {
    aiAccess?: AiAccessState;
    entryUrls?: Record<string, string>;
    optionLabels?: OptionLabels;
    errors?: Record<string, string>;
    formActions?: Record<string, RecordActionState>;
    live?: LiveEndpoint;
    query?: Partial<TableQuery>;
    groups?: RecordGroup[];
    summaries?: TableSummaries;
    lazyStates?: LazyStates;
    tabCounts?: Record<string, number>;
    paginator?: Omit<Paginator, 'data'>;
    searchCapped?: boolean;
    savedViews?: SavedViews;
    renderHooks?: RenderHookComponent[];
};

/** A resource's form, on the page of `operation`, over `record`. */
export type FormScene = {
    form: Form;
    operation: Operation;
    record: ResourceRecord;
    props?: SceneProps;
};

/** A record's infolist, as its View page shows it. */
export type InfolistScene = { infolist: Infolist; record: ResourceRecord; props?: SceneProps };

/**
 * A resource's list page over `records`, each of which allows everything: every ability, every record action and every
 * bulk action, and the user may run each of the toolbar's actions that run on no record. A table with header actions
 * is a relation manager's, which its owner's page shows.
 */
export type ListScene = { resource: Resource; records: ResourceRecord[]; props?: SceneProps };

/** A dashboard's widgets, with each one's data by its name, as the page's `widget:{name}` props carry it. */
export type WidgetsScene = { widgets: Widget[]; data: Record<string, unknown>; props?: SceneProps };

/**
 * A dashboard's whole page at its `url`, with no filter applied: its title, its filters above its widgets or behind
 * its header's button, and its widgets in its columns, with each one's data by its name, as the page's
 * `widget:{name}` props carry it.
 */
export type DashboardScene = { dashboard: Dashboard; data: Record<string, unknown> };

/** The panel's components of the render hook `hook`, as its shared `panel.renderHooks` lists them. */
export type RenderHookScene = { hook: RenderHook; renderHooks: RenderHookComponent[] };

/**
 * A custom page of the panel, `component` as the server's `CustomPage` names it, at `url`, in the panel's layout, with
 * its title, its content's width, its `Props` and the header actions that the user may see, which run at
 * `{url}/actions/{name}`.
 */
export type CustomPageScene = {
    page: {
        component: string;
        url: string;
        props: {
            title: string;
            maxContentWidth?: Width | null;
            props: unknown;
            headerActions: ActionItem[];
        };
    };
};

/**
 * The header of `record`'s page, or of the resource's list without one, with `actions`, each of which the user may run,
 * just after a click on the trigger of the action `open`: its modal or its confirmation shows when it has one. The
 * actions run on the record, or on no record from the list.
 */
export type ActionScene = {
    actions: ActionItem[];
    open: string;
    resource: Resource;
    record?: ResourceRecord;
    props?: SceneProps;
};

/**
 * The user menu of a logged-in user, with a group of links, or the tenant menu of the user's tenant, with an item and
 * no switcher, each where the top bar places it, closed until its trigger opens it.
 */
export type MenuScene = { menu: 'user' | 'tenant'; props?: SceneProps };

/**
 * A resource's whole page, without the panel's navigation: its list over `records`, which creates and edits in a modal
 * for a `simple` resource, or its create, edit or View page of `record`, as the page receives it, with the actions in
 * the page's header. The records allow everything, as a `ListScene`'s do.
 */
export type ResourcePageScene = {
    resourcePage: 'index' | 'create' | 'edit' | 'view';
    resource: Resource;
    simple?: boolean;
    records?: ResourceRecord[];
    record?: ResourceRecord;
    headerActions: ActionItem[];
    props?: SceneProps;
};

/**
 * The toasts of the notifications that a request sent, in their order, as the page's flash `toasts` carries them to
 * the page that the request leads to.
 */
export type NotificationScene = { toasts: Notification[] };

/**
 * What a renderer renders for a case, on a page of the panel at `/admin`, in `en`, with Halogen's `en` catalog: the
 * corpus renders forms, infolists, lists, widgets and dashboards, and the element cases those, a render hook's
 * components, alone or in the places of the parts that hold them, the user and tenant menus, and a custom page. The
 * docs' previews render those, an action's modal, a resource's whole page and a notification's toast.
 */
export type Scene =
    | FormScene
    | InfolistScene
    | ListScene
    | WidgetsScene
    | DashboardScene
    | RenderHookScene
    | CustomPageScene
    | ActionScene
    | ResourcePageScene
    | NotificationScene
    | MenuScene;

/** Unmounts what a mount rendered. */
export type Unmount = () => void | Promise<void>;

/**
 * The renderer's binding of the suites: it renders `scene` into `container`, which is in the document, with the
 * renderer's own components, as the panel's pages render them, and resolves once it has rendered, to the function that
 * unmounts it.
 */
export type Mount = (scene: Scene, container: HTMLElement) => Unmount | Promise<Unmount>;
