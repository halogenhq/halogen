<script setup lang="ts">
import {
    afterVisits,
    keepPageOnRefusal,
    resourceCacheTag,
    withRecordOrder,
    type Resource,
    type ResourceRecord,
} from '@halogenhq/core';
import { router } from '@inertiajs/vue3';
import { computed, provide } from 'vue';
import { SortableList } from '@/components/fields/sortable';
import { ROW_MOVES } from '@/components/table/data-table-cells';
import type { ListRow, RowStateOf } from '@/components/table/use-rows-context';
import { TableBody } from '@/components/ui/table';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';
import ReorderRow from './reorder-row.vue';
import RowMoves from './row-moves.vue';

const { resource, base, rows } = defineProps<{
    resource: Resource;
    base: string;
    rows: ListRow[];
    // A record's own colour, over the opaque row that moves.
    tint: (row: ListRow) => string | undefined;
    stateOf: RowStateOf;
    instructions: string;
}>();
defineSlots<{ cells: (scope: { row: ListRow }) => unknown }>();
const t = useTranslator();
provide(ROW_MOVES, RowMoves);
const byKey = computed(() => new Map(rows.map((row) => [row.id, row])));

// One write at a time, so two quick drops can't land out of order.
const reorder = (keys: string[], key: string) =>
    void afterVisits().then(() =>
        router.post(
            `${base}/reorderings`,
            { keys, key },
            {
                preserveScroll: true,
                preserveState: true,
                invalidateCacheTags: resourceCacheTag(resource.slug),
                optimistic: (props) =>
                    props.records
                        ? {
                              records: withRecordOrder(
                                  props.records as { data: ResourceRecord[] },
                                  resource.recordRouteKeyName,
                                  keys,
                              ),
                          }
                        : undefined,
                onHttpException: keepPageOnRefusal(t, toast),
            },
        ),
    );
</script>

<template>
    <SortableList :keys="rows.map((row) => row.id)" @reorder="reorder">
        <template #render="{ props, children }">
            <TableBody v-bind="props"><component :is="children" /></TableBody>
        </template>
        <template #default="{ order }">
            <template v-for="key in order" :key="key">
                <ReorderRow
                    v-if="byKey.has(key)"
                    :state="stateOf(byKey.get(key)!)"
                    :instructions="instructions"
                    :tint="tint(byKey.get(key)!)"
                >
                    <slot name="cells" :row="byKey.get(key)!" />
                </ReorderRow>
            </template>
        </template>
    </SortableList>
</template>
