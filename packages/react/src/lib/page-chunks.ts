import { BAND_FOLDS_BELOW, pageStarter } from '@halogenhq/core';
import { chunks as controls } from '@/components/form/form-chunks';
import { isBelow } from '@/hooks/use-breakpoint';

// What only some of the panel's pages draw, each part from a chunk of its own.
export const chunks = {
    // The list of shortcuts, which the layout starts once a page has drawn.
    shortcutSheet: () => import('@/components/shell/shortcut-sheet'),
    // A stat writes its moments, sizes and lengths of time with code that no other part of a page needs.
    statsOverview: () => import('@/components/widgets/stats-overview'),
    // A stat's range picker, on UI SDK's list box, which an overview without ranges never loads.
    widgetSelect: () => import('@/components/widgets/widget-select'),
    chart: () => import('@/components/widgets/chart'),
    // Recharts, which draws in the browser alone, after the chart's canvas and table.
    chartDrawing: () => import('@/components/widgets/chart-drawing'),
    tableWidget: () => import('@/components/widgets/table'),
    tableCalendar: () => import('@/components/table/data-table-calendar'),
    tablePlanner: () => import('@/components/table/data-table-planner'),
    screenTable: () => import('@/components/screens/screen-table'),
    // A phone number, which brings every country's numbering plan.
    phoneNumber: () => import('@/components/phone-number'),
    // A dashboard's widgets as the user arranges them, with the menus and the drag.
    dashboardLayout: () => import('@/components/widgets/dashboard-layout'),
    headerActions: () => import('@/components/actions/page-header-actions'),
    // The profile's second factors, with their code inputs.
    multiFactorAuthentication: () => import('@/components/multi-factor-authentication'),
    // The profile's section of the devices that the user is logged in on.
    devices: () => import('@/components/devices'),
    // The profile's switch of the discussions' emails.
    discussionMail: () => import('@/components/discussion-mail'),
    // The profile's section that deletes the account, with its confirmation.
    accountDeletion: () => import('@/components/account-deletion'),
    // A record page's managers, whose tabs import the form's group, which an Edit or View page without one leaves out.
    relationManagers: () => import('@/components/relation-managers/relation-managers'),
    relationManager: () => import('@/components/relation-managers/relation-manager-table'),
    recordModal: () => import('@/components/relation-managers/relation-manager-form'),
    // A record's discussion, which only a page that has one starts as it loads.
    discussionButton: () => import('@/components/discussions/discussion-button'),
    // The links to a record's neighbours, on a page that a list led to.
    recordNeighbours: () => import('@/components/record-neighbours'),
    // The content locales' switcher, of a form, a list or an infolist that names them.
    localeSwitcher: () => import('@/components/form/locale-switcher'),
};

// Starts the code of the controls, the charts and the tables that the page's props name, as the page's own code starts
// rather than once each of them is drawn. Nothing waits for it: each part shows its placeholder until it has loaded.
export const { startChunks, startRecordModal } = pageStarter(
    chunks,
    controls,
    // While the window's class isn't known, a chart that may fold waits for its band to draw it.
    () => isBelow(BAND_FOLDS_BELOW) ?? true,
);
