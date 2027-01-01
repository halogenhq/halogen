import { isBuiltin, isContent, isEntry, isLayout, isPresented } from './components';
import type {
    BuiltinComponent,
    Component,
    InertiaPage,
    Operation,
    PageComponent,
    SharedProps,
    Widget,
} from './contract.gen';
import { countsBandChart, isBandOpen } from './counts-band';
import { showsTable } from './page-props';
import { listOf } from './record-navigation';

// What only some of the panel's pages draw, which a renderer imports from chunks of their own.
export type PagePart =
    | 'statsOverview'
    | 'chart'
    | 'chartDrawing'
    | 'tableWidget'
    | 'tableCalendar'
    | 'tablePlanner'
    | 'screenTable'
    | 'phoneNumber'
    | 'headerActions'
    | 'multiFactorAuthentication'
    | 'devices'
    | 'discussionMail'
    | 'accountDeletion'
    | 'relationManagers'
    | 'relationManager'
    | 'recordModal'
    | 'discussionButton'
    | 'recordNeighbours'
    | 'localeSwitcher';

// A component by its name, an infolist's `entry`, or the `value` that a View page shows in place of a field's control.
/** @internal */
export type FormPart = BuiltinComponent['component'] | 'entry' | 'value';

type Load = () => Promise<unknown>;

type Props<Name extends PageComponent> = Extract<InertiaPage, { component: Name }>['props'];
type Drawn = { components: Component[] };
type Localized = { locales?: unknown };
type Frame = { headerWidgets: Widget[]; footerWidgets: Widget[]; discussion?: unknown };

// Starts what the components draw, nested ones included, of what `controls` imports. On a View page, a field that shows
// its value loads the values' chunk rather than its control's. The promise settles once every chunk has loaded or failed.
/** @internal */
export function startControls(
    controls: { [Part in FormPart]?: Load },
    components: Component[],
    operation: Operation,
): Promise<unknown> {
    const started: (Promise<unknown> | undefined)[] = [];
    for (const component of components) {
        if (!isBuiltin(component)) continue;
        if (isEntry(component)) started.push(controls.entry?.());
        else if (operation === 'view' && !isLayout(component) && !isContent(component) && isPresented(component))
            started.push(controls.value?.());
        else started.push(controls[component.component]?.());
        if ('children' in component) started.push(startControls(controls, component.children, operation));
        if (component.component === 'Builder')
            for (const block of component.blocks) started.push(startControls(controls, block.children, operation));
    }
    return Promise.allSettled(started);
}

// Starts what a page's props name: the controls, the charts and the tables. A host's page names none. `isNarrow` says
// whether the window folds the chart beside a list's counts, and runs for such a list alone.
/** @internal */
export function pageStarter(
    // An infolist's switcher is the form's, unless the renderer draws it from a chunk of its own.
    chunks: Record<PagePart, Load> & { infolistLocaleSwitcher?: Load },
    controls: { [Part in FormPart]?: Load },
    isNarrow: () => boolean,
) {
    const auth = ({ form }: { form?: Drawn }) => startForm(form);
    const pages: { [Name in PageComponent]?: (props: Props<Name> & SharedProps, url: string) => void } = {
        'Halogen/Auth/Login': auth,
        'Halogen/Auth/Register': auth,
        'Halogen/Auth/RequestPasswordReset': auth,
        'Halogen/Auth/ResetPassword': auth,
        'Halogen/Dashboard': ({ dashboard }) => {
            if (!dashboard) return;
            startWidgets(dashboard.widgets);
            if (dashboard.headerActions?.length) void chunks.headerActions();
            startForm(dashboard.filters);
        },
        'Halogen/Pages/Show': (props) => {
            const { page, record, discussion } = props;
            startFrame(props);
            if (page.headerActions?.length || discussion) void chunks.headerActions();
            if (props.multiFactorAuthentication) void chunks.multiFactorAuthentication();
            if (props.devices) void chunks.devices();
            if (props.discussionMail) void chunks.discussionMail();
            if (props.accountDeletion) void chunks.accountDeletion();
            startForm(page.form, !page.submit ? 'view' : record ? 'edit' : 'create');
            if (props.table) void chunks.tableWidget();
        },
        'Halogen/Resources/Index': (props) => {
            const { resource, recordModal, headerWidgets } = props;
            const band = resource && countsBandChart(resource.table, headerWidgets);
            const folded = band && !isBandOpen(props, isNarrow()) ? band : undefined;
            startWidgets([...headerWidgets, ...props.footerWidgets].filter((widget) => widget !== folded));
            startLocales(resource?.table);
            if (resource?.table.columns.some((column) => 'phone' in column && column.phone)) void chunks.phoneNumber();
            if (props.query?.layout === 'calendar') void chunks.tableCalendar();
            if (props.query?.layout === 'planner') void chunks.tablePlanner();
            if (recordModal) startRecordModal(resource?.form, recordModal.record ? 'edit' : 'create');
        },
        'Halogen/Screens/Show': ({ view }) => {
            const types = new Set(view.parts.map((part) => part.type));
            if (types.has('chart')) startChart();
            if (types.has('table')) void chunks.screenTable();
        },
        'Halogen/Resources/Create': ({ resource }) => startForm(resource?.form),
        'Halogen/Resources/Edit': (props, url) => {
            startRecordPage(props, url);
            startForm(props.resource?.form, 'edit');
        },
        'Halogen/Resources/View': (props, url) => {
            startRecordPage(props, url);
            const infolist = props.resource?.infolist;
            if (infolist?.locales) void (chunks.infolistLocaleSwitcher ?? chunks.localeSwitcher)();
            if (infolist) void startControls(controls, infolist.components, 'view');
            else startForm(props.resource?.form, 'view');
            if (props.aiAccess) void controls.AiAccess?.();
        },
    };

    function startChunks({ component, url, props }: { component: string; url: string; props: object }) {
        if (Object.hasOwn(pages, component))
            (pages[component as PageComponent] as (props: object, url: string) => void)(props, url);
    }

    // A simple resource's form over its list.
    function startRecordModal(form: Drawn | undefined, operation: Operation) {
        void chunks.recordModal();
        startForm(form, operation);
    }

    function startRecordPage(props: Props<'Halogen/Resources/Edit'> | Props<'Halogen/Resources/View'>, url: string) {
        startFrame(props);
        if (listOf(url) !== undefined && !props.resource?.withoutRecordNavigation) void chunks.recordNeighbours();
        if (props.relationManagers.length === 0) return;
        void chunks.relationManagers();
        void chunks.relationManager();
    }

    // The widgets around a page, and its record's discussion.
    function startFrame({ headerWidgets, footerWidgets, discussion }: Frame) {
        startWidgets([...headerWidgets, ...footerWidgets]);
        if (discussion) void chunks.discussionButton();
    }

    function startForm(form: (Drawn & Localized) | undefined, operation: Operation = 'create') {
        startLocales(form);
        if (form) void startControls(controls, form.components, operation);
    }

    // A form or a list that names the content locales draws their switcher above it.
    function startLocales(part: Localized | undefined) {
        if (part?.locales) void chunks.localeSwitcher();
    }

    function startChart() {
        void chunks.chart();
        void chunks.chartDrawing();
    }

    function startWidgets(widgets: Widget[]) {
        const names = new Set<string>(widgets.map((widget) => widget.component));
        if (names.has('StatsOverviewWidget')) void chunks.statsOverview();
        if (names.has('ChartWidget')) startChart();
        if (widgets.some(showsTable)) void chunks.tableWidget();
        if (names.has('CalendarWidget')) void chunks.tableCalendar();
        if (names.has('PlannerWidget')) void chunks.tablePlanner();
    }

    return { startChunks, startRecordModal };
}
