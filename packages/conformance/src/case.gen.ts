import type {
    ActionItem,
    AiAccessState,
    BoardColumnRecords,
    ColumnSummaries,
    Dashboard,
    FileDetailsByPath,
    FileUrls,
    FilterIndicator,
    Form,
    Infolist,
    LiveEndpoint,
    MessageKey,
    Notification,
    Operation,
    OptionLabels,
    PageComponent,
    Paginator,
    PlannerRow,
    RecordActionState,
    RecordGroup,
    RecordParents,
    RenderHook,
    RenderHookComponent,
    Resource,
    ResourceRecord,
    ResourcesIndexProps,
    SavedViews,
    TableQuery,
    ValidationErrors,
    Widget,
    Width
} from '@halogenhq/core';

/**
 * A case of the schema corpus (D31), each item of a corpus file's `cases`: a form, an infolist, a list page, a dashboard's widgets or a dashboard's page that the builders produce, what to click on it, and what it must then show.
 *
 * This interface was referenced by `HalogenConformanceCases`'s JSON-Schema
 * via the `definition` "CorpusCase".
 */
export type CorpusCase = {
    /**
     * What the case's test is called.
     */
    name: string;
    /**
     * What the page must show once the clicks are done.
     */
    expect: Query[];
    /**
     * What to click before the expectations, the first element each query finds, in turn: an action's trigger, or a row's menu and then its item.
     */
    click?: RoleQuery | RoleQuery[];
} & CorpusScene;
/**
 * A scene that the corpus renders: a form, an infolist, a list, a dashboard's widgets or a dashboard's page.
 *
 * This interface was referenced by `HalogenConformanceCases`'s JSON-Schema
 * via the `definition` "CorpusScene".
 */
export type CorpusScene = FormScene | InfolistScene | ListScene | WidgetsScene | DashboardScene;
/**
 * A scene outside the corpus, which the element suite and the docs' previews render: a render hook's components, a custom page, an action's modal, the user and tenant menus, a resource's whole page, any other page and a notification's toasts.
 *
 * This interface was referenced by `HalogenConformanceCases`'s JSON-Schema
 * via the `definition` "PreviewScene".
 */
export type PreviewScene =
    RenderHookScene | CustomPageScene | ActionScene | MenuScene | ResourcePageScene | PageScene | NotificationScene;
/**
 * What a case expects the page to show, as Testing Library queries it: an element of a role, with its name or not, a control by its label, or a text, its own or the panel's; or an element that carries one of the renderer contract's `data-halogen-*` hooks, with `text` as its whole text, where the hook itself is what the case checks.
 *
 * This interface was referenced by `HalogenConformanceCases`'s JSON-Schema
 * via the `definition` "Query".
 */
export type Query =
    | RoleQuery
    | {
          label: string;
      }
    | {
          text: string | Message;
      }
    | {
          hook: `data-halogen-${string}`;
          text: string;
      };
/**
 * What a renderer renders for a case, on a page of the panel at `/admin`, in `en`, with Halogen's `en` catalog: a scene of the corpus, or one that the element suite and the docs' previews render.
 *
 * This interface was referenced by `HalogenConformanceCases`'s JSON-Schema
 * via the `definition` "Scene".
 */
export type Scene = CorpusScene | PreviewScene;

/**
 * The cases of the conformance suites, as their files hold them: a case of the schema corpus, `CorpusCase`, each item of a corpus file's `cases`, which the contract's suites validate in every language, and the scenes that a renderer renders, those of the corpus and those that the element suite and the docs' previews render.
 */
export interface HalogenConformanceCases {
    [k: string]: unknown;
}
/**
 * The header of `record`'s page, or of the resource's list without one, with `actions`, each of which the user may run, just after a click on the trigger of the action `open`: its modal or its confirmation shows when it has one. The actions run on the record, or on no record from the list.
 *
 * This interface was referenced by `HalogenConformanceCases`'s JSON-Schema
 * via the `definition` "ActionScene".
 */
export interface ActionScene {
    actions: ActionItem[];
    /**
     * The name of the action whose trigger the scene clicks.
     */
    open: string;
    /**
     * The resource whose page the header is.
     */
    resource: Resource;
    /**
     * The record that the actions run on.
     */
    record?: ResourceRecord;
    props?: SceneProps;
}
/**
 * The page's props beside a scene's schema, each a prop of the page that holds the scene, with the shape that the page's props give it: the entries' URLs, the URLs of a form's files and of their downloads, the files that its fields open, the labels of the options that a select shows, the errors of a failed save, what the form's actions that run on the server are for the user, and the endpoint that a live field sends the form's state to; for a list, what its query applies over the first page and the page size, what its custom filters keep, the groups of its records, the columns of their board, the summaries of its columns, the values of its lazy columns by route key, how many records each tab with a badge keeps, the numbered page that its records are, without its `data`, when they aren't all the records on one page, whether its search engine found more records than the list reads, and the user's saved views of it with whether they may share theirs; for a form that places the user's AI access, its state; the render hooks' components that the panel shares, which render in the places of the parts that the scene draws; and any other prop of the page that the scene sets.
 *
 * This interface was referenced by `HalogenConformanceCases`'s JSON-Schema
 * via the `definition` "SceneProps".
 */
export interface SceneProps {
    /**
     * What the page that holds the scene has over the props that the scene gives it, each as the server sends it, with `panel`'s over the panel's, and the page's `url`.
     */
    page?: Record<string, unknown>;
    /**
     * The accessible names, in `en`, of the buttons that the scene presses in order once it has drawn, such as `Filters`. The scene shows what the last one opens.
     *
     * @minItems 1
     */
    press?: [string, ...string[]];
    /**
     * The user's AI access, which a form's `AiAccess` component shows.
     */
    aiAccess?: AiAccessState;
    /**
     * The URLs that the entries link to, by name.
     */
    entryUrls?: Record<string, string>;
    /**
     * The URLs of the files that the record's file fields hold.
     */
    fileUrls?: FileUrls;
    /**
     * The URLs that download the files of the record's `downloadable` fields.
     */
    downloadUrls?: FileUrls;
    /**
     * The files that the record's `openable` fields open over the page.
     */
    fileDetails?: FileDetailsByPath;
    /**
     * The labels of the records that the relationship fields have chosen.
     */
    optionLabels?: OptionLabels;
    /**
     * The errors of a save that failed validation, by field.
     */
    errors?: ValidationErrors;
    /**
     * What each of the form's actions that run on the server is for the user, by name.
     */
    formActions?: Record<string, RecordActionState>;
    /**
     * Where a live field sends the form's state, which no page prop holds: the form's own endpoint.
     */
    live?: LiveEndpoint;
    /**
     * What the list's query sets over its first page, with nothing searched, grouped or filtered, each as the page's query holds it.
     */
    query?: Partial<TableQuery>;
    /**
     * What the custom filters that the query sets keep, by filter name.
     */
    filterIndicators?: Record<string, FilterIndicator[]>;
    /**
     * The groups of the page's records, in order.
     */
    groups?: RecordGroup[];
    /**
     * The columns of the records' board, in order.
     */
    boardColumns?: BoardColumnRecords[];
    /**
     * The rows of the records' planner, in order.
     */
    plannerRows?: PlannerRow[];
    /**
     * The parent of each record that has one, in a table that shows as a tree.
     */
    recordParents?: RecordParents | null;
    /**
     * The summaries of the page's records, when they aren't all that match.
     */
    pageSummaries?: ColumnSummaries;
    /**
     * The summaries of all the records that match.
     */
    allSummaries?: ColumnSummaries;
    /**
     * The values of the table's lazy columns, by the route key of each record and then by column name.
     */
    lazyStates?: NonNullable<ResourcesIndexProps['lazyStates']>;
    /**
     * How many records each tab with a badge keeps, by name.
     */
    tabCounts?: Record<string, number>;
    /**
     * The numbered page that the records are, without its `data`, which the scene's records are, as the page's paginator holds it.
     */
    paginator?: Omit<Paginator, 'data'>;
    /**
     * Whether the search engine found more records than the list reads of it.
     */
    searchCapped?: boolean;
    /**
     * The user's views of the list and those that others share.
     */
    savedViews?: SavedViews;
    /**
     * The render hooks' components that the panel shares, which render in the places of the parts that the scene draws.
     */
    renderHooks?: RenderHookComponent[];
}
/**
 * A query by role, with the element's accessible name or not, which is what a case clicks.
 *
 * This interface was referenced by `HalogenConformanceCases`'s JSON-Schema
 * via the `definition` "RoleQuery".
 */
export interface RoleQuery {
    role: string;
    name?: string | Message;
}
/**
 * A name in the panel's own words, such as a built-in action's: the key of its message in Halogen's catalog, which hosts translate by that key, so that a frozen corpus doesn't hold a renderer's wording.
 *
 * This interface was referenced by `HalogenConformanceCases`'s JSON-Schema
 * via the `definition` "Message".
 */
export interface Message {
    message: MessageKey;
    replace?: {
        [k: string]: string;
    };
}
/**
 * A resource's form, on the page of `operation`, over `record`.
 *
 * This interface was referenced by `HalogenConformanceCases`'s JSON-Schema
 * via the `definition` "FormScene".
 */
export interface FormScene {
    /**
     * The form, as the resource's schema holds it.
     */
    form: Form;
    /**
     * The page that shows the form.
     */
    operation: Operation;
    /**
     * The record that the form shows, as the page receives it.
     */
    record: ResourceRecord;
    /**
     * The name of the field whose list the scene opens, such as a select's.
     */
    open?: string;
    props?: SceneProps;
}
/**
 * A record's infolist, as its View page shows it.
 *
 * This interface was referenced by `HalogenConformanceCases`'s JSON-Schema
 * via the `definition` "InfolistScene".
 */
export interface InfolistScene {
    /**
     * The infolist, as the resource's schema holds it.
     */
    infolist: Infolist;
    /**
     * The record, with the states of its entries.
     */
    record: ResourceRecord;
    props?: SceneProps;
}
/**
 * A resource's list page over `records`, each of which allows everything: every ability, every record action and every bulk action, and the user may run each of the toolbar's actions that run on no record. A table with header actions is a relation manager's, which its owner's page shows.
 *
 * This interface was referenced by `HalogenConformanceCases`'s JSON-Schema
 * via the `definition` "ListScene".
 */
export interface ListScene {
    /**
     * The resource, with its table.
     */
    resource: Resource;
    /**
     * The records of the list's page.
     */
    records: ResourceRecord[];
    props?: SceneProps;
}
/**
 * A dashboard's widgets, with each one's data by its name, as the page's `widget:{name}` props carry it.
 *
 * This interface was referenced by `HalogenConformanceCases`'s JSON-Schema
 * via the `definition` "WidgetsScene".
 */
export interface WidgetsScene {
    /**
     * The widgets, in their order.
     */
    widgets: Widget[];
    /**
     * Each widget's data, by its name, its kind's own.
     */
    data: Record<string, unknown>;
    props?: SceneProps;
}
/**
 * A dashboard's whole page at its `url`, with no filter applied: its title, its filters above its widgets or behind its header's button, and its widgets in its columns, with each one's data by its name, as the page's `widget:{name}` props carry it.
 *
 * This interface was referenced by `HalogenConformanceCases`'s JSON-Schema
 * via the `definition` "DashboardScene".
 */
export interface DashboardScene {
    /**
     * The dashboard, with its widgets.
     */
    dashboard: Dashboard;
    /**
     * Each widget's data, by its name, its kind's own.
     */
    data: Record<string, unknown>;
    props?: SceneProps;
}
/**
 * A custom page of the panel, `component` as the server's `CustomPage` names it, at `url`, in the panel's layout, with its title, its content's width, its `Props` and the header actions that the user may see, which run at `{url}/actions/{name}`.
 *
 * This interface was referenced by `HalogenConformanceCases`'s JSON-Schema
 * via the `definition` "CustomPageScene".
 */
export interface CustomPageScene {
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
    props?: SceneProps;
}
/**
 * The user menu of a logged-in user, with a group of links, or the tenant menu of the user's tenant, with an item and no switcher, each where the top bar places it, closed until its trigger opens it.
 *
 * This interface was referenced by `HalogenConformanceCases`'s JSON-Schema
 * via the `definition` "MenuScene".
 */
export interface MenuScene {
    menu: 'user' | 'tenant';
    props?: SceneProps;
}
/**
 * The toasts of the notifications that a request sent, in their order, as the page's flash `toasts` carries them to the page that the request leads to.
 *
 * This interface was referenced by `HalogenConformanceCases`'s JSON-Schema
 * via the `definition` "NotificationScene".
 */
export interface NotificationScene {
    toasts: Notification[];
}
/**
 * Any page that Halogen renders, by its Inertia component, in its own layout: a member's error page in the panel's, and anyone else's in none. The props that the server sends it are its `props.page`, `url` among them where the page has one. It has no navigation or top bar unless its `panel` gives them.
 *
 * This interface was referenced by `HalogenConformanceCases`'s JSON-Schema
 * via the `definition` "PageScene".
 */
export interface PageScene {
    component: PageComponent;
    /**
     * The page's address, `/admin` unless it says.
     */
    address?: string;
    props: SceneProps;
}
/**
 * The panel's components of the render hook `hook`, as its shared `panel.renderHooks` lists them.
 *
 * This interface was referenced by `HalogenConformanceCases`'s JSON-Schema
 * via the `definition` "RenderHookScene".
 */
export interface RenderHookScene {
    /**
     * The place that the scene renders.
     */
    hook: RenderHook;
    /**
     * The panel's components of render hooks.
     */
    renderHooks: RenderHookComponent[];
}
/**
 * A resource's whole page, without the panel's navigation: its list over `records`, which creates and edits in a modal for a `simple` resource, or its create, edit or View page of `record`, as the page receives it, with the actions in the page's header. The records allow everything, as a `ListScene`'s do.
 *
 * This interface was referenced by `HalogenConformanceCases`'s JSON-Schema
 * via the `definition` "ResourcePageScene".
 */
export interface ResourcePageScene {
    resourcePage: 'index' | 'create' | 'edit' | 'view';
    /**
     * The resource, with its form, its table and its infolist.
     */
    resource: Resource;
    simple?: boolean;
    records?: ResourceRecord[];
    /**
     * The record of a create, edit or View page.
     */
    record?: ResourceRecord;
    headerActions: ActionItem[];
    props?: SceneProps;
}
