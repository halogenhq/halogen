<script setup lang="ts">
import { sameJson } from '@halogenhq/core';
import type { FilterOf } from '@halogenhq/core/filters';
import { completeRules, readGroup, writeGroup, type Group } from '@halogenhq/core/query-builder';
import { shallowRef, watch } from 'vue';
import GroupEditor from './group-editor.vue';
import type { FilterEmits, FilterProps } from '@/components/filters/filter-select';
import { useTranslator } from '@/lib/i18n';

// The filter's value holds the rules that say enough to filter, while the builder keeps the others as the user writes
// them.
const { filter: builder, value, labelId } = defineProps<FilterProps<FilterOf<'QueryBuilder'>>>();
const emit = defineEmits<FilterEmits>();

const t = useTranslator();
const group = shallowRef(readGroup(value));
// What the builder last sent, so that the value coming back from the list keeps the rules still being written.
let sent = value;
watch(
    () => value,
    (next, seen) => {
        if (sameJson(next, seen) || sameJson(next, sent)) return;
        sent = next;
        group.value = readGroup(next);
    },
);

function update(next: Group) {
    group.value = next;
    const written = writeGroup(completeRules(next, builder.constraints));
    if (sameJson(written, sent)) return;
    sent = written;
    emit('change', written);
}
</script>

<template>
    <div role="group" :aria-labelledby="labelId" class="flex flex-col gap-2">
        <p v-if="group.length === 0" class="text-sm text-muted-foreground">
            {{ t('table.filters.query_builder.empty') }}
        </p>
        <GroupEditor :group="group" :depth="1" :context="{ builder, root: group }" @change="update" />
    </div>
</template>
