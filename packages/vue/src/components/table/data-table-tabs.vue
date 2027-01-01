<script setup lang="ts">
import type { TableTab } from '@halogenhq/core';
import { cappedCount } from '@halogenhq/core/table';
import { shallowRef, type ComponentPublicInstance } from 'vue';
import Icon from '@/components/icon.vue';
import StatusBadge from '@/components/patterns/status-badge.vue';
import { TabsList, TabsTrigger } from '@/components/ui/tabs';
import { elementOf } from '@/lib/element-of';
import { useTranslator } from '@/lib/i18n';
import { useSelectedTabInView } from '@/lib/use-selected-tab-in-view';

const { active, counts, countLimit } = defineProps<{
    tabs: TableTab[];
    active: string | undefined;
    // By name, for the tabs that show a badge, once the server counted them, unless the page says them elsewhere.
    counts?: Record<string, number>;
    countLimit?: number | null;
    // What the tabs are of, such as "Posts".
    label: string;
}>();
const t = useTranslator();
const row = shallowRef<HTMLElement | null>(null);
const setRow = (drawn: ComponentPublicInstance | Element | null) => (row.value = elementOf(drawn));
useSelectedTabInView(row, () => active);

function badge(count: number) {
    const capped = cappedCount(count, countLimit);
    return capped === null ? count : t('table.tabs.capped_count', { count: capped });
}
// A status colour marks records that wait, so an empty tab's count stays gray.
const colorOf = (tab: TableTab) => (counts?.[tab.name] ? (tab.badgeColor ?? undefined) : undefined);
</script>

<template>
    <TabsList
        :ref="setRow"
        variant="line"
        data-halogen-tabs=""
        :aria-label="t('table.tabs', { label })"
        class="h-12! max-w-full justify-start gap-4 overflow-x-auto supports-[animation-timeline:scroll()]:scroll-fade-x p-0"
    >
        <TabsTrigger
            v-for="tab in tabs"
            :key="tab.name"
            :value="tab.name"
            :data-halogen-tab="tab.name"
            :data-halogen-state="tab.name === active ? 'active' : 'inactive'"
            class="h-full focus-visible:ring-inset group-data-horizontal/tabs:after:-bottom-px"
        >
            <Icon v-if="tab.icon" :name="tab.icon" aria-hidden="true" />{{ tab.label
            }}<StatusBadge v-if="tab.badgeCount && counts?.[tab.name] !== undefined" :color="colorOf(tab)">{{
                badge(counts[tab.name]!)
            }}</StatusBadge>
        </TabsTrigger>
    </TabsList>
</template>
