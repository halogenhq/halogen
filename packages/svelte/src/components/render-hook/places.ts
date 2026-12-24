import type { RenderHook as Hook } from '@halogenhq/core';
import { cn } from '@/lib/cn';

const BAR = 'flex items-center gap-2 *:contents';
const COLUMN = 'flex flex-col gap-2';
const FIELDS = 'flex flex-col gap-4';
const SECTIONS = 'flex flex-col gap-3 sm:gap-5';
// The tenant menu stands in the sidebar or in the bar.
const TENANT = cn(COLUMN, 'in-data-halogen-topbar:flex-row in-data-halogen-topbar:items-center');

// How a place spaces what it holds, and sets it off a neighbour that has no gap of its own. `null` is for a place
// outside the page's layout: the document's head, and the end of its body, which holds what floats or draws nothing.
export const PLACES: Record<Hook, string | null> = {
    headEnd: null,
    bodyEnd: null,
    loginFormBefore: FIELDS,
    loginFormAfter: FIELDS,
    requestPasswordResetFormBefore: FIELDS,
    requestPasswordResetFormAfter: FIELDS,
    resetPasswordFormBefore: FIELDS,
    resetPasswordFormAfter: FIELDS,
    sidebarNavStart: cn(COLUMN, 'p-2'),
    sidebarNavEnd: cn(COLUMN, 'p-2'),
    userMenuBefore: COLUMN,
    userMenuAfter: COLUMN,
    topbarStart: BAR,
    topbarEnd: BAR,
    tenantMenuBefore: TENANT,
    tenantMenuAfter: TENANT,
    globalSearchBefore: BAR,
    globalSearchAfter: BAR,
    contentBefore: SECTIONS,
    contentAfter: SECTIONS,
    pageHeaderHeadingBefore: cn(COLUMN, 'mb-1'),
    pageHeaderHeadingAfter: cn(COLUMN, 'mt-1'),
    pageHeaderActionsBefore: cn(BAR, 'flex-wrap justify-end'),
    pageHeaderActionsAfter: cn(BAR, 'flex-wrap justify-end'),
    pageHeaderWidgetsBefore: SECTIONS,
    pageHeaderWidgetsAfter: SECTIONS,
    pageFooterWidgetsBefore: SECTIONS,
    pageFooterWidgetsAfter: SECTIONS,
    subNavigationBefore: cn(COLUMN, 'mb-2'),
    subNavigationAfter: cn(COLUMN, 'mt-2'),
    listRecordsTabsStart: SECTIONS,
    listRecordsTabsEnd: cn(COLUMN, 'in-data-[slot=card]:px-4 in-data-[slot=card]:pt-3'),
    listRecordsTableBefore: SECTIONS,
    listRecordsTableAfter: SECTIONS,
    relationManagerBefore: SECTIONS,
    relationManagerAfter: SECTIONS,
    tableToolbarStart: BAR,
    tableToolbarEnd: BAR,
    tableEmptyStateEnd: cn(COLUMN, 'w-full'),
    tableRecordActionsBefore: BAR,
    tableRecordActionsAfter: BAR,
    formStart: FIELDS,
    formEnd: FIELDS,
    actionModalContentBefore: FIELDS,
    actionModalContentAfter: FIELDS,
    tableWidgetStart: SECTIONS,
    tableWidgetEnd: SECTIONS,
    userMenuItemsBefore: 'flex flex-col',
    userMenuItemsAfter: 'flex flex-col',
    tenantMenuItemsBefore: 'flex flex-col gap-1',
    tenantMenuItemsAfter: 'flex flex-col gap-1',
};
