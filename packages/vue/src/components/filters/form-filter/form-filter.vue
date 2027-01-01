<script setup lang="ts">
import { sameJson, type FilterValue } from '@halogenhq/core';
import type { FormQueryFilter } from '@halogenhq/core/filters';
import { ref, watch } from 'vue';
import FilterForm from './filter-form.vue';
import type { FilterEmits, FilterProps } from '@/components/filters/filter-select';

// A value that comes from elsewhere, as a chip that clears a field or Reset, starts the form again from it.
const props = defineProps<FilterProps<FormQueryFilter>>();
const emit = defineEmits<FilterEmits>();

// What the form last sent, which comes back from the list without starting the form again.
let sent = props.value;
const version = ref(0);
watch(
    () => props.value,
    (incoming, seen) => {
        if (sameJson(incoming, seen) || sameJson(incoming, sent)) return;
        sent = incoming;
        version.value += 1;
    },
);

function send(next: FilterValue | undefined) {
    if (sameJson(next, sent)) return;
    sent = next;
    emit('change', next);
}
</script>

<template>
    <FilterForm :key="version" v-bind="props" @change="send" />
</template>
