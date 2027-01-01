import { BAND_FOLDS_BELOW, pageStarter } from '@halogenhq/core';
import { chunks as controls } from '@/components/form/form-chunks';
import { isBelow } from '@/lib/use-breakpoint';

// What only some of the panel's pages draw, each part from a chunk of its own.
export const chunks = {
    // The list of shortcuts, which the layout starts once a page has drawn.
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
    tablePlanner: () => import('@/components/table/data-table-planner/data-table-planner.vue'),
    screenTable: () => import('@/components/screens/screen-table.vue'),
    // A phone number, which brings every country's numbering plan.
    phoneNumber: () => import('@/components/phone-number.vue'),
    // A dashboard's widgets as the user arranges them, and what the header shows then.
    customizedWidgets: () => import('@/components/widgets/dashboard-layout/customized-widgets.vue'),
    layoutTools: () => import('@/components/widgets/dashboard-layout/layout-tools.vue'),
    headerActions: () => import('@/components/actions/page-header-actions.vue'),
    // The profile's second factors, with their code inputs.
    multiFactorAuthentication: () => import('@/components/multi-factor-authentication.vue'),
    // The profile's section of the devices that the user is logged in on.
    devices: () => import('@/components/devices.vue'),
    // The profile's switch of the discussions' emails.
    discussionMail: () => import('@/components/discussion-mail.vue'),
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

// Starts the code of the controls, the charts and the tables that the page's props name, as the page's own code starts
// rather than once each of them is drawn. Nothing waits for it: each part shows its placeholder until it has loaded.
export const { startChunks, startRecordModal } = pageStarter(
    chunks,
    controls,
    // While the window's class isn't known, a chart that may fold waits for its band to draw it.
    () => isBelow(BAND_FOLDS_BELOW) ?? true,
);
