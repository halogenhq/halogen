<script setup lang="ts">
import type { FilterOf } from '@halogenhq/core/filters';
import { computed, useId } from 'vue';
import type { FilterEmits, FilterProps } from '@/components/filters/filter-select';
import { Checkbox } from '@/components/ui/checkbox';
import { Label } from '@/components/ui/label';
import { Switch } from '@/components/ui/switch';

// At the height of the controls it lines up with.
const { filter, value } = defineProps<FilterProps<FilterOf<'QueryFilter'>>>();
const emit = defineEmits<FilterEmits>();

const id = useId();
const on = computed(() => value === '1' || value === 'true');
const change = (checked: boolean | 'indeterminate') => emit('change', checked === true ? '1' : undefined);
</script>

<template>
    <div class="choice-row flex h-8 items-center gap-2">
        <Switch v-if="filter.toggle === true" :id="id" :checked="on" @checked-change="change" />
        <Checkbox v-else :id="id" :checked="on" @checked-change="change" />
        <Label :for="id">{{ filter.label }}</Label>
    </div>
</template>
