<script lang="ts">
import { lazyPart } from '@/lib/lazy';

// A page whose chart stands beside the tabs' counts loads them with it.
const TabCounts = lazyPart(() => import('@/components/table/tab-counts/tab-counts.vue'));
const CountedPhoneTabs = lazyPart(() => import('@/components/table/tab-counts/counted-phone-tabs.vue'));
// The saved views' code, which lays the columns out as the user's default view does, loads with a list that keeps them.
const SavedViewLayout = lazyPart(() => import('@/components/table/saved-views-menu/saved-view-layout.vue'));
</script>

<script setup lang="ts">
import type { Resource, SavedViews, TableLayout } from '@halogenhq/core';
import type { HeadingLevel } from '@halogenhq/core/table';
import { computed, inject, shallowRef } from 'vue';
import { RenderHook } from '@/components/render-hook';
import PartSuspense from '@/components/suspense.vue';
import { COUNTS_PLACE } from '@/components/table/late-props';
import { Skeleton } from '@/components/ui/skeleton';
import { Tabs, TabsContent } from '@/components/ui/tabs';
import { Bare } from '@/lib/bare';
import { cn } from '@/lib/cn';
import { useIsHydrated } from '@/lib/use-hydrated';
import CountedTabs from './counted-tabs.vue';
import ListBody from './list-body.vue';
import ListCard from './list-card.vue';
import ListHeading from './list-heading.vue';

// A list's region: its heading, its tabs and its filters' sidebar around it.
const { resource, embedded, isCard, headingLevel } = defineProps<{
    resource: Resource;
    embedded: boolean;
    // Whether the list lies on a card of its own.
    isCard: boolean;
    // On a card that another part draws.
    isFlush?: boolean;
    // A phone's window, where the tabs that the page counts stand with their counts alone.
    narrow: boolean;
    headingLevel?: HeadingLevel;
    savedViews: SavedViews | null | undefined;
    url: string;
    // The query's tab, or the table's default, or its first, and from a click on another, that one.
    tab: string | undefined;
    // The side of a sidebar of filters.
    side: 'start' | 'end' | null;
}>();
const emit = defineEmits<{ layout: [layout: TableLayout]; tab: [name: string] }>();
defineSlots<{
    default?: () => unknown;
    // At the end of the heading's line in an embedded card.
    headingEnd?: () => unknown;
    // The saved views' menu, at the end of the tabs' row.
    viewsMenu?: () => unknown;
    sidebar?: () => unknown;
    // The modals of the rows' actions and previews.
    modals?: () => unknown;
}>();

const tabs = computed(() => resource.table.tabs ?? []);
const countsPlace = inject(COUNTS_PLACE, shallowRef<HTMLElement | null>(null));
// The band hydrates before the list, whose tabs the server drew in place.
const isHydrated = useIsHydrated();
const place = computed(() => (isHydrated.value ? countsPlace.value : null));
const counted = computed(() => ({
    tabs: tabs.value,
    countLimit: resource.table.countLimit,
    label: resource.navigationLabel,
}));
const heading = computed(() => ({
    heading: resource.table.heading,
    description: resource.table.description,
    level: headingLevel,
}));
const isHeaded = computed(() => !!(resource.table.heading || resource.table.description));
// An embedded card's heading is in it, of a widget's size, on the line of its tabs where it has the room.
const headsCard = computed(() => embedded && isCard);
</script>

<template>
    <div data-halogen-table="" :class="cn('@container/list flex min-w-0 flex-col', !isFlush && 'gap-4')">
        <PartSuspense v-if="savedViews">
            <SavedViewLayout :views="savedViews" :url="url" @layout="(layout) => emit('layout', layout)" />
        </PartSuspense>
        <div v-if="isHeaded && !headsCard" class="flex flex-col gap-1"><ListHeading v-bind="heading" /></div>
        <RenderHook v-if="!embedded" hook="listRecordsTabsStart" />
        <component :is="isCard || isFlush ? ListCard : Bare" v-bind="isCard || isFlush ? { isFlush } : {}">
            <!-- The tabs' list loads beside the panel, never around it, so that the list stays mounted as it does. -->
            <Tabs
                v-if="tabs.length > 0 && tab !== undefined"
                :value="tab"
                :class="isCard ? 'gap-0' : 'gap-4'"
                @update:value="(name: string | null) => name !== null && emit('tab', name)"
            >
                <Teleport v-if="place" :to="place">
                    <PartSuspense>
                        <CountedPhoneTabs v-if="narrow" v-bind="counted" />
                        <TabCounts v-else v-bind="counted" :active="tab" @tab="(name) => emit('tab', name)" />
                    </PartSuspense>
                </Teleport>
                <div
                    v-if="!(narrow && place)"
                    :class="
                        cn(
                            'flex min-w-0 items-center gap-x-6',
                            isCard && 'border-b px-4',
                            headsCard && 'flex-wrap @2xl/list:flex-nowrap',
                        )
                    "
                >
                    <div
                        v-if="headsCard && isHeaded"
                        class="flex shrink-0 flex-col gap-0.5 pt-4 @2xl/list:py-3.5"
                        :class="$slots.headingEnd ? '@max-2xl/list:flex-1' : '@max-2xl/list:basis-full'"
                    >
                        <ListHeading v-bind="heading" in-card />
                    </div>
                    <div
                        class="min-w-0 flex-1 self-end"
                        :class="
                            $slots.headingEnd &&
                            isHeaded &&
                            '@max-2xl/list:order-1 @max-2xl/list:mt-1 @max-2xl/list:basis-full'
                        "
                    >
                        <PartSuspense>
                            <CountedTabs v-bind="counted" :active="tab" :without-counts="!!place" />
                            <template #fallback>
                                <div class="flex h-12 items-center">
                                    <Skeleton aria-hidden="true" class="h-6 w-64 max-w-full" />
                                </div>
                            </template>
                        </PartSuspense>
                    </div>
                    <div
                        v-if="headsCard && $slots.headingEnd"
                        class="shrink-0 @max-2xl/list:self-start @max-2xl/list:pt-4"
                    >
                        <slot name="headingEnd" />
                    </div>
                    <slot name="viewsMenu" />
                </div>
                <RenderHook v-if="!embedded" hook="listRecordsTabsEnd" />
                <TabsContent :value="tab" class="flex flex-col">
                    <ListBody :is-card="isCard" :side="side">
                        <template #sidebar><slot name="sidebar" /></template>
                        <slot />
                    </ListBody>
                </TabsContent>
            </Tabs>
            <template v-else>
                <div
                    v-if="headsCard && (isHeaded || $slots.headingEnd)"
                    class="flex items-baseline gap-4 p-4 [&+*_[data-slot=list-card-band]:first-child]:pt-0"
                >
                    <div class="flex min-w-0 flex-1 flex-col gap-0.5"><ListHeading v-bind="heading" in-card /></div>
                    <slot name="headingEnd" />
                </div>
                <RenderHook v-if="!embedded" hook="listRecordsTabsEnd" />
                <ListBody :is-card="isCard" :side="side">
                    <template #sidebar><slot name="sidebar" /></template>
                    <slot />
                </ListBody>
            </template>
        </component>
        <slot name="modals" />
    </div>
</template>
