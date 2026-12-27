<script lang="ts">
// The fade over each edge of the row where items scroll out of view, as `watchScrollEdges` marks it.
const FADE = [
    'before:pointer-events-none before:absolute before:inset-y-0 before:start-0 before:z-1 before:w-6 before:bg-linear-to-r before:from-background before:opacity-0 before:transition-opacity before:duration-100 rtl:before:bg-linear-to-l data-[scrolled-start]:before:opacity-100',
    'after:pointer-events-none after:absolute after:inset-y-0 after:end-0 after:z-1 after:w-6 after:bg-linear-to-l after:from-background after:opacity-0 after:transition-opacity after:duration-100 rtl:after:bg-linear-to-r data-[scrolled-end]:after:opacity-100',
];
</script>

<script setup lang="ts">
import { watchScrollEdges, type NavigationBadge, type SubNavigationItem } from '@halogenhq/core';
import { usePage } from '@inertiajs/vue3';
import { computed, useTemplateRef, watchPostEffect } from 'vue';
import Icon from '@/components/icon.vue';
import PanelLink from '@/components/panel-link.vue';
import { RenderHook } from '@/components/render-hook';
import { NavBadge } from '@/components/shell/nav-main';
import { Tabs, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';
import { useIsBelow } from '@/lib/use-breakpoint';
import { useKeptList } from '@/lib/use-kept-list';
import { useSelectedTabInView } from '@/lib/use-selected-tab-in-view';

// UI SDK's route tabs: each item is a link, the open page selects its own, and the visit that a link starts updates the
// selection, so the tabs have no change handler. Manual activation keeps the arrow keys from starting a visit on each
// press; Enter follows the focused link. At the start or the end, from `lg` up, the items are a column beside the page.
const { items } = defineProps<{ items?: SubNavigationItem[] | null }>();
const t = useTranslator();
const panel = usePanel();
const page = usePage<{ subNavigationBadges?: Record<string, NavigationBadge> }>();
const keptList = useKeptList();
const narrow = useIsBelow('lg');
const position = computed(() => panel.value.subNavigationPosition ?? 'start');
const column = computed(() => position.value !== 'top' && !narrow.value);
const active = computed(() => items?.find((item) => item.isActive)?.url ?? null);
const badge = (item: SubNavigationItem) => page.props.subNavigationBadges?.[item.url];

const edges = useTemplateRef('edges');
const row = useTemplateRef('row');
watchPostEffect((onCleanup) => {
    const stop = watchScrollEdges(edges.value, row.value);
    if (stop) onCleanup(stop);
});
useSelectedTabInView(row, active);
</script>

<template>
    <slot v-if="!items?.length" />
    <div
        v-else
        :data-halogen-sub-navigation="position"
        :class="
            cn(
                'flex min-w-0 gap-3 sm:gap-5',
                column ? 'items-start' : 'flex-col',
                column && position === 'end' && 'flex-row-reverse',
            )
        "
    >
        <nav :aria-label="t('layout.sub_navigation')" :class="cn('min-w-0', column && 'w-56 shrink-0')">
            <RenderHook hook="subNavigationBefore" />
            <!-- The page stays outside the tabs' root, whose orientation the registry's tab lists in it would take. -->
            <Tabs
                :value="active"
                activation="manual"
                :orientation="column ? 'vertical' : 'horizontal'"
                class="flex-col"
            >
                <div ref="edges" :class="cn('relative', !column && ['-m-1', FADE])">
                    <div ref="row" :class="cn(!column && 'overflow-x-auto p-1')">
                        <TabsList
                            variant="line"
                            :aria-label="t('layout.sub_navigation')"
                            :class="
                                column
                                    ? 'w-full'
                                    : 'w-max min-w-full justify-start gap-6 p-0 shadow-[inset_0_-1px_var(--border)] group-data-horizontal/tabs:h-11 max-sm:gap-4'
                            "
                        >
                            <!-- The labels keep the page's edge, and their targets meet between them. -->
                            <TabsTrigger
                                v-for="item in items"
                                :key="item.url"
                                :value="item.url"
                                :aria-current="item.isActive ? 'page' : undefined"
                                :class="
                                    cn(
                                        'flex-none group-data-horizontal/tabs:-mx-px group-data-horizontal/tabs:h-full group-data-horizontal/tabs:px-0 group-data-horizontal/tabs:after:bottom-0 group-data-vertical/tabs:min-h-8',
                                        !column &&
                                            'before:absolute before:-inset-x-2 before:inset-y-0 sm:before:-inset-x-3',
                                    )
                                "
                            >
                                <template #render="{ props, children }">
                                    <PanelLink :href="keptList(item.url)" v-bind="props">
                                        <component :is="children" />
                                    </PanelLink>
                                </template>
                                <!-- A phone's row has room for the labels of a record's pages alone. -->
                                <Icon
                                    v-if="item.icon"
                                    :name="item.icon"
                                    aria-hidden="true"
                                    :class="item.label ? 'max-sm:hidden' : undefined"
                                />
                                {{ item.label }}
                                <NavBadge v-if="badge(item)" :badge="badge(item)!" />
                            </TabsTrigger>
                        </TabsList>
                    </div>
                </div>
            </Tabs>
            <RenderHook hook="subNavigationAfter" />
        </nav>
        <div class="min-w-0 flex-1"><slot /></div>
    </div>
</template>
