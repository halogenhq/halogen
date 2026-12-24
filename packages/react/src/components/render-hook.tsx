import {
    placeOf,
    renderHooksAt,
    type RenderHook as Hook,
    type RenderHookComponent,
    type RenderHookProps,
} from '@halogenhq/core';
import type { Page } from '@inertiajs/core';
import { usePage, WhenVisible } from '@inertiajs/react';
import { memo } from 'react';
import { HostComponent } from '@/components/host-component';
import { cn } from '@/lib/cn';
import { usePanel, usePlace } from '@/lib/panel-context';

type Props = { hook: Hook; recordKey?: string };

// Most places hold nothing, and leave the page unread.
export function RenderHook(props: Props) {
    const isPlaced = usePanel()?.renderHooks?.some((item) => item.hook === props.hook);
    return isPlaced ? <PlacedHook {...props} /> : null;
}

// A component whose props each visit computes for the user on the page waits for the optional shared prop
// `renderHookProps`, which the page asks for once the component scrolls into view.
function PlacedHook({ hook, recordKey }: Props) {
    const { renderHookProps } = usePage<{ renderHookProps?: Record<string, unknown> | null }>().props;
    const items = useRenderHook(hook).map((item, index) => {
        const key = `${item.component}-${index}`;
        if (item.propsKey == null)
            return <HookComponent key={key} name={item.component} props={item.props} recordKey={recordKey} />;
        const props = renderHookProps?.[item.propsKey];
        return (
            <WhenVisible key={key} data="renderHookProps" fallback={null}>
                {props !== undefined && <HookComponent name={item.component} props={props} recordKey={recordKey} />}
            </WhenVisible>
        );
    });
    const place = PLACES[hook];
    if (items.length === 0 || place === null) return items;
    return (
        <div data-slot="render-hook" className={cn('not-has-[>:not(:empty)]:hidden', place)}>
            {items.map((item) => (
                // A block of its own, so that the column's gap applies and a button in it keeps its width.
                <div key={item.key} className="min-w-0 empty:hidden">
                    {item}
                </div>
            ))}
        </div>
    );
}

const BAR = 'flex items-center gap-2 *:contents';
// A phone's top bar keeps its own buttons in view: the name of the page above gives way first, then the place at the
// bar's start, then the others, each of which scrolls sideways.
const TOPBAR = cn(BAR, 'max-md:no-scrollbar max-md:-m-1 max-md:min-w-0 max-md:overflow-x-auto max-md:p-1');
const COLUMN = 'flex flex-col gap-2';
const FIELDS = 'flex flex-col gap-4';
const SECTIONS = 'flex flex-col gap-3 sm:gap-5';
// The tenant menu stands in the sidebar or in the bar.
const TENANT = cn(COLUMN, 'in-data-halogen-topbar:flex-row in-data-halogen-topbar:items-center');

// How a place spaces what it holds, and sets it off a neighbour that has no gap of its own. `null` is for a place
// outside the page's layout: the document's head, and the end of its body, which holds what floats or draws nothing.
const PLACES: Record<Hook, string | null> = {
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
    topbarStart: cn(TOPBAR, 'max-md:shrink-99'),
    topbarEnd: TOPBAR,
    tenantMenuBefore: TENANT,
    tenantMenuAfter: TENANT,
    globalSearchBefore: TOPBAR,
    globalSearchAfter: TOPBAR,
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

// `recordKey` is the row's, in a hook of each row of a table.
const HookComponent = memo(function HookComponent({ name, props, recordKey }: RenderHookProps & { name: string }) {
    return <HostComponent name={name} props={recordKey === undefined ? { props } : { props, recordKey }} />;
});

// A layout asks for them to leave out an empty place.
export function useRenderHook(hook: Hook): RenderHookComponent[] {
    const place = usePlace();
    return renderHooksAt(usePanel()?.renderHooks, place).filter((item) => item.hook === hook);
}

export function needsHeadingProps(item: RenderHookComponent) {
    return item.propsKey != null && (item.hook === 'pageHeaderHeadingBefore' || item.hook === 'pageHeaderHeadingAfter');
}

// In any hook of the page.
export function renderHooksOn(page: Page): RenderHookComponent[] {
    const { panel } = page.props as { panel?: { renderHooks?: RenderHookComponent[] } };
    return renderHooksAt(panel?.renderHooks, placeOf(page));
}
