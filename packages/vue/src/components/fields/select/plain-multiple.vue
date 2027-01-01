<script setup lang="ts">
import { listData } from '@halogenhq/core/choices';
import { ChosenValue, SelectOptions, Trigger, type ListEmits, type ListProps } from '@/components/fields/select-parts';
import { Select, SelectContent } from '@/components/ui/select';

const { choice, value } = defineProps<ListProps>();
const emit = defineEmits<ListEmits>();

// A multiple select offers no more options once it holds `maxItems`.
const isDisabled = (key: string) =>
    choice.disabledOptions.includes(key) ||
    (choice.maxItems !== null && value.length >= choice.maxItems && !value.includes(key));
</script>

<template>
    <Select
        multiple
        virtual-focus
        :name="choice.name"
        :items="listData(choice, isDisabled)"
        :item-to-label="choice.label"
        :placeholder="choice.placeholder"
        :required="choice.required"
        :disabled="choice.disabled"
        :read-only="choice.readOnly"
        :value="value"
        @value-change="(keys: string[]) => emit('change', keys)"
    >
        <Trigger :choice="choice" @blur="emit('blur')"><ChosenValue :choice="choice" /></Trigger>
        <SelectContent :side="choice.side" :align-item-with-trigger="choice.side === undefined">
            <SelectOptions :choice="choice" :is-disabled="isDisabled" />
        </SelectContent>
    </Select>
</template>
