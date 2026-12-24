<script lang="ts">
import type { RenderHook as Hook } from '@halogenhq/core';
import { cn } from '@/lib/cn';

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
</script>

<script setup lang="ts">
import type { RenderHookComponent } from '@halogenhq/core';
import { usePage, WhenVisible } from '@inertiajs/vue3';
import { computed } from 'vue';
import HostComponent from '@/components/host-component.vue';
import { useRenderHook } from './hooks';

// A component whose props each visit computes for the user on the page waits for the optional shared prop
// `renderHookProps`, which the page asks for once the component scrolls into view.
const { hook, recordKey } = defineProps<{
    hook: Hook;
    // The row's, in a hook of each row of a table.
    recordKey?: string;
}>();
const page = usePage<{ renderHookProps?: Record<string, unknown> | null }>();
const items = useRenderHook(hook);
const place = computed(() => PLACES[hook]);

const isLazy = (item: RenderHookComponent) => item.propsKey != null;
const loaded = (item: RenderHookComponent) => page.props.renderHookProps?.[item.propsKey!];
const bound = (props: unknown) => (recordKey === undefined ? { props } : { props, recordKey });
</script>

<template>
    <div
        v-if="items.length > 0 && place !== null"
        data-slot="render-hook"
        :class="cn('not-has-[>:not(:empty)]:hidden', place)"
    >
        <!-- A block of its own, so that the column's gap applies and a button in it keeps its width. -->
        <div v-for="(item, index) in items" :key="`${item.component}-${index}`" class="min-w-0 empty:hidden">
            <WhenVisible v-if="isLazy(item)" data="renderHookProps">
                <HostComponent v-if="loaded(item) !== undefined" :name="item.component" :props="bound(loaded(item))" />
                <template #fallback />
            </WhenVisible>
            <HostComponent v-else :name="item.component" :props="bound(item.props)" />
        </div>
    </div>
    <template v-for="(item, index) in items" v-else :key="`${item.component}-${index}`">
        <WhenVisible v-if="isLazy(item)" data="renderHookProps">
            <HostComponent v-if="loaded(item) !== undefined" :name="item.component" :props="bound(loaded(item))" />
            <template #fallback />
        </WhenVisible>
        <HostComponent v-else :name="item.component" :props="bound(item.props)" />
    </template>
</template>
