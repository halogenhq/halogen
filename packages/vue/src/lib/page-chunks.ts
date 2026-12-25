import {
    BAND_FOLDS_BELOW,
    countsBandChart,
    isBandOpen,
    listOf,
    type Component,
    type InertiaPage,
    type Operation,
    type PageComponent,
    type SharedProps,
    type Widget,
} from '@halogenhq/core';
import { chunks as controls, preload } from '@/components/form/form-chunks';
import { isBelow } from '@/lib/use-breakpoint';
import { isHalogenPage } from '@/lib/pages';

// What only some of the panel's pages draw, each part from a chunk of its own.
export const chunks = {
    // The search and the list of shortcuts, which the layout starts once a page has drawn, so that the first letters typed
    // find their field.
    commandPalette: () => import('@/components/shell/command-palette/command-palette.vue'),
    shortcutSheet: () => import('@/components/shell/shortcut-sheet/shortcut-sheet.vue'),
    // A stat writes its moments, sizes and lengths of time with code that no other part of a page needs.
    statsOverview: () => import('@/components/widgets/stats-overview/stats-overview-widget.vue'),
    // A stat's range picker, on UI SDK's list box, which an overview without ranges never loads.
    widgetSelect: () => import('@/components/widgets/widget-select.vue'),
    chart: () => import('@/components/widgets/chart/chart-widget.vue'),
    // The drawing, which runs in the browser alone, after the chart's canvas and table.
    chartDrawing: () => import('@/components/widgets/chart/chart-drawing.vue'),
    tableWidget: () => import('@/components/widgets/table.vue'),
    tableCalendar: () => import('@/components/table/data-table-calendar/data-table-calendar.vue'),
    screenTable: () => import('@/components/screens/screen-table.vue'),
    // A phone number, which brings every country's numbering plan.
    phoneNumber: () => import('@/components/phone-number.vue'),
    dashboardFilters: () => import('@/components/widgets/dashboard-filters/dashboard-filters.vue'),
    dashboardFilterTrigger: () => import('@/components/widgets/dashboard-filters/dashboard-filter-trigger.vue'),
    // The chart above a list, beside its tabs' counts.
    headerActions: () => import('@/components/actions/page-header-actions.vue'),
    // The profile's second factors, with their code inputs.
    multiFactorAuthentication: () => import('@/components/multi-factor-authentication.vue'),
    // The profile's section that deletes the account, with its confirmation.
    accountDeletion: () => import('@/components/account-deletion.vue'),
    // A record page's managers, whose tabs import the form's group, which an Edit or View page without one leaves out.
    relationManagers: () => import('@/components/relation-managers/relation-managers.vue'),
    relationManager: () => import('@/components/relation-managers/relation-manager-table.vue'),
    recordModal: () => import('@/components/relation-managers/relation-manager-form/record-modal.vue'),
    // A record's discussion, which only a page that has one starts as it loads.
    discussionButton: () => import('@/components/discussions/discussion-button.vue'),
    // The links to a record's neighbours, on a page that a list led to.
    recordNeighbours: () => import('@/components/record-neighbours.vue'),
    // The content locales' switcher, of a form, a list or an infolist that names them.
    localeSwitcher: () => import('@/components/form/locale-switcher.vue'),
    infolistLocaleSwitcher: () => import('@/components/form/infolist-locale-switcher.vue'),
};

type Props<Name extends PageComponent> = Extract<InertiaPage, { component: Name }>['props'];
type Drawn = { components: Component[] };

const starts: { [Name in PageComponent]?: (props: Props<Name> & SharedProps, url: string) => void } = {
    'Halogen/Auth/Login': ({ form }) => startForm(form),
    'Halogen/Auth/Register': ({ form }) => startForm(form),
    'Halogen/Auth/RequestPasswordReset': ({ form }) => startForm(form),
    'Halogen/Auth/ResetPassword': ({ form }) => startForm(form),
    'Halogen/Dashboard': ({ dashboard }) => {
        if (!dashboard) return;
        startWidgets(dashboard.widgets);
        if (dashboard.headerActions?.length) void chunks.headerActions();
        if (!dashboard.filters) return;
        void (dashboard.filtersInModal ? chunks.dashboardFilterTrigger() : chunks.dashboardFilters());
        startForm(dashboard.filters);
    },
    'Halogen/Pages/Show': ({
        page,
        record,
        table,
        headerWidgets,
        footerWidgets,
        discussion,
        multiFactorAuthentication,
        accountDeletion,
    }) => {
        startWidgets([...headerWidgets, ...footerWidgets]);
        if (page.headerActions?.length || discussion) void chunks.headerActions();
        if (discussion) void chunks.discussionButton();
        if (multiFactorAuthentication) void chunks.multiFactorAuthentication();
        if (accountDeletion) void chunks.accountDeletion();
        startForm(page.form, !page.submit ? 'view' : record ? 'edit' : 'create');
        if (table) void chunks.tableWidget();
    },
    'Halogen/Resources/Index': (props) => {
        const { resource, query, recordModal, headerWidgets, footerWidgets } = props;
        const band = resource && countsBandChart(resource.table, headerWidgets);
        const folded = band && !isBandOpen(props, isBelow(BAND_FOLDS_BELOW)) ? band : undefined;
        startWidgets([...headerWidgets, ...footerWidgets].filter((widget) => widget !== folded));
        startLocales(resource?.table);
        if (resource?.table.columns.some((column) => 'phone' in column && column.phone)) void chunks.phoneNumber();
        if (query?.layout === 'calendar') void chunks.tableCalendar();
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
        if (infolist?.locales) void chunks.infolistLocaleSwitcher();
        if (infolist) void preload(infolist.components, 'view');
        else startForm(props.resource?.form, 'view');
        if (props.aiAccess) void controls.AiAccess();
    },
};

// Starts the code of the controls, the charts and the tables that the page's props name, as the page's own code starts
// rather than once Vue draws each of them. Nothing waits for it: each part shows its placeholder until it has loaded.
export function startChunks({ component, url, props }: { component: string; url: string; props: object }) {
    if (isHalogenPage(component))
        (starts[component] as ((props: object, url: string) => void) | undefined)?.(props, url);
}

// A simple resource's form over its list.
export function startRecordModal(form: Drawn | undefined, operation: Operation) {
    void chunks.recordModal();
    startForm(form, operation);
}

function startRecordPage(
    {
        resource,
        relationManagers,
        headerWidgets,
        footerWidgets,
        discussion,
    }: Props<'Halogen/Resources/Edit'> | Props<'Halogen/Resources/View'>,
    url: string,
) {
    startWidgets([...headerWidgets, ...footerWidgets]);
    if (discussion) void chunks.discussionButton();
    if (listOf(url) !== undefined && !resource?.withoutRecordNavigation) void chunks.recordNeighbours();
    if (relationManagers.length === 0) return;
    void chunks.relationManagers();
    void chunks.relationManager();
}

function startForm(form: (Drawn & Localized) | undefined, operation: Operation = 'create') {
    startLocales(form);
    if (form) void preload(form.components, operation);
}

type Localized = { locales?: unknown };

// A form, a list or an infolist that names the content locales draws their switcher above it.
function startLocales(part: Localized | undefined) {
    if (part?.locales) void chunks.localeSwitcher();
}

function startChart() {
    void chunks.chart();
    void chunks.chartDrawing();
}

function startWidgets(widgets: Widget[]) {
    if (widgets.some((widget) => widget.component === 'StatsOverviewWidget')) void chunks.statsOverview();
    if (widgets.some((widget) => widget.component === 'ChartWidget')) startChart();
    if (widgets.some((widget) => widget.component === 'TableWidget')) void chunks.tableWidget();
    if (widgets.some((widget) => widget.component === 'CalendarWidget')) {
        void chunks.tableWidget();
        void chunks.tableCalendar();
    }
}
