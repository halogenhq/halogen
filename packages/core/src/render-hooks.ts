import type { PageComponent, RenderHook, RenderHookComponent } from './contract.gen';

// The page's component and the slug of its resource, if any, which a render hook's component names its pages by.
/** @internal */
export type Place = { component: string; resource: string | undefined };

/** @internal */
export function placeOf({ component, props }: { component: string; props: object }): Place {
    const { resource } = props as { resource?: { slug?: string } };
    return { component, resource: resource?.slug };
}

// The render hooks' components that `place` shows.
/** @internal */
export function renderHooksAt(hooks: RenderHookComponent[] | undefined, { component, resource }: Place) {
    return (hooks ?? []).filter(
        (item) =>
            (!item.pages?.length || item.pages.includes(component as PageComponent)) &&
            (!item.resources?.length || (resource !== undefined && item.resources.includes(resource))),
    );
}

// Those in any hook of the page.
/** @internal */
export function renderHooksOn(page: { component: string; props: object }): RenderHookComponent[] {
    const { panel } = page.props as { panel?: { renderHooks?: RenderHookComponent[] } };
    return renderHooksAt(panel?.renderHooks, placeOf(page));
}

// Whether every page that has the place shows it above its content, so that the props which each visit computes for it
// come with the page, in `pageHookProps`. Any other place's load once it shows, in `renderHookProps`.
/** @internal */
export function isAboveContent(hook: RenderHook): boolean {
    return ABOVE_CONTENT.includes(hook);
}

const ABOVE_CONTENT: RenderHook[] = ['contentBefore', 'pageHeaderHeadingBefore', 'pageHeaderHeadingAfter', 'formStart'];

const BAR = 'flex items-center gap-2 *:contents';

// The top bar keeps its own buttons in view: the name of the page above gives way first, then the places around them, each
// of which scrolls sideways. On a phone the one at the bar's start gives way before the others.
const TOPBAR = `${BAR} -m-1 no-scrollbar min-w-0 overflow-x-auto p-1`;

const COLUMN = 'flex flex-col gap-2';

const FIELDS = 'flex flex-col gap-4';

const SECTIONS = 'flex flex-col gap-3 sm:gap-5';

// The tenant menu stands in the sidebar or in the bar.
const TENANT = `${COLUMN} in-data-halogen-topbar:flex-row in-data-halogen-topbar:items-center`;

// How a place spaces what it holds, and sets it off a neighbour that has no gap of its own. `null` is for a place
// outside the page's layout: the document's head, and the end of its body, which holds what floats or draws nothing.
const CLASSES: Record<RenderHook, string | null> = {
    headEnd: null,
    bodyEnd: null,
    loginFormBefore: FIELDS,
    loginFormAfter: FIELDS,
    requestPasswordResetFormBefore: FIELDS,
    requestPasswordResetFormAfter: FIELDS,
    resetPasswordFormBefore: FIELDS,
    resetPasswordFormAfter: FIELDS,
    sidebarNavStart: `${COLUMN} p-2`,
    sidebarNavEnd: `${COLUMN} p-2`,
    userMenuBefore: COLUMN,
    userMenuAfter: COLUMN,
    topbarStart: `${TOPBAR} max-md:shrink-99`,
    topbarEnd: TOPBAR,
    tenantMenuBefore: TENANT,
    tenantMenuAfter: TENANT,
    globalSearchBefore: TOPBAR,
    globalSearchAfter: TOPBAR,
    contentBefore: SECTIONS,
    contentAfter: SECTIONS,
    pageHeaderHeadingBefore: `${COLUMN} mb-1`,
    pageHeaderHeadingAfter: `${COLUMN} mt-1`,
    pageHeaderActionsBefore: `${BAR} flex-wrap justify-end`,
    pageHeaderActionsAfter: `${BAR} flex-wrap justify-end`,
    pageHeaderWidgetsBefore: SECTIONS,
    pageHeaderWidgetsAfter: SECTIONS,
    pageFooterWidgetsBefore: SECTIONS,
    pageFooterWidgetsAfter: SECTIONS,
    subNavigationBefore: `${COLUMN} mb-2`,
    subNavigationAfter: `${COLUMN} mt-2`,
    listRecordsTabsStart: SECTIONS,
    listRecordsTabsEnd: `${COLUMN} in-data-[slot=card]:px-4 in-data-[slot=card]:pt-3`,
    listRecordsTableBefore: SECTIONS,
    listRecordsTableAfter: SECTIONS,
    relationManagerBefore: SECTIONS,
    relationManagerAfter: SECTIONS,
    tableToolbarStart: BAR,
    tableToolbarEnd: BAR,
    tableEmptyStateEnd: `${COLUMN} w-full`,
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

/** @internal */
export function renderHookClass(hook: RenderHook): string | null {
    return CLASSES[hook];
}
