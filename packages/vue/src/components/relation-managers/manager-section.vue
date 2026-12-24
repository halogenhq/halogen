<script lang="ts">
import { lazyPart } from '@/lib/lazy';
import { chunks } from '@/lib/page-chunks';

const RelationManagerTable = lazyPart(chunks.relationManager);
</script>

<script setup lang="ts">
import {
    managerProp,
    type NavigationBadge,
    type RelationManagerTab,
    type Resource,
    type ResourceRecord,
} from '@halogenhq/core';
import { h, useId, type FunctionalComponent } from 'vue';
import Icon from '@/components/icon.vue';
import TableSkeleton from '@/components/relation-managers/manager-skeleton.vue';
import PartSuspense from '@/components/suspense.vue';
import WhenShown from '@/components/when-shown.vue';
import { Bare } from '@/lib/bare';
import TabBadge from './tab-badge.vue';

const {
    tab,
    badge,
    heading = false,
    eager = false,
} = defineProps<{
    tab: RelationManagerTab;
    badge?: NavigationBadge;
    // Shows the manager under its own heading, rather than under its tab's.
    heading?: boolean;
    // Loads the table as it mounts, rather than once it shows.
    eager?: boolean;
    // While the open tab's URL is still being written.
    wait: boolean;
    resource: Resource;
    record: ResourceRecord;
    readOnly: boolean;
}>();

const id = useId();

const Title: FunctionalComponent = () =>
    h('h2', { id, class: 'flex min-w-0 items-center gap-2 text-base font-semibold' }, [
        tab.icon ? h(Icon, { name: tab.icon, class: 'size-4 text-muted-foreground' }) : null,
        tab.label,
        badge ? h(TabBadge, { badge }) : null,
    ]);
</script>

<template>
    <component :is="heading ? 'section' : Bare" v-bind="heading ? { 'aria-labelledby': id, class: 'min-w-0' } : {}">
        <WhenShown :prop="managerProp(tab.name)" :eager="eager && !wait" :wait="wait">
            <PartSuspense>
                <RelationManagerTable :name="tab.name" :owner="resource" :record="record" :read-only="readOnly">
                    <template v-if="heading" #heading><Title /></template>
                </RelationManagerTable>
                <template #fallback>
                    <TableSkeleton :label="tab.label">
                        <template v-if="heading" #heading><Title /></template>
                    </TableSkeleton>
                </template>
            </PartSuspense>
            <template #fallback>
                <TableSkeleton :label="tab.label">
                    <template v-if="heading" #heading><Title /></template>
                </TableSkeleton>
            </template>
        </WhenShown>
    </component>
</template>
