<script setup lang="ts">
import { listData, isLocked } from '@halogenhq/core/choices';
import { SelectClear } from '@ui-sdk/vue/select';
import { computed } from 'vue';
import {
    ChosenValue,
    ClearButton,
    SelectOptions,
    Trigger,
    type SingleEmits,
    type SingleProps,
} from '@/components/fields/select-parts';
import { Select, SelectContent } from '@/components/ui/select';

// A nullable column's select clears with the button between its value and its chevron, which UI SDK keeps beside the
// trigger, since a button can't hold another. Like the plain multiple select, it keeps the focus on its trigger while
// its list is open, as WAI-ARIA's select-only combobox does, with `virtualFocus`.
const { choice } = defineProps<SingleProps>();
const emit = defineEmits<SingleEmits>();
const isDisabled = (key: string) => choice.disabledOptions.includes(key);
const clears = computed(() => choice.clearable && !isLocked(choice));
</script>

<template>
    <Select
        virtual-focus
        :name="choice.name"
        :items="listData(choice, isDisabled)"
        :item-to-label="choice.label"
        :placeholder="choice.placeholder"
        :required="choice.required"
        :disabled="choice.disabled"
        :read-only="choice.readOnly"
        :value="value"
        @value-change="(key: string | null) => emit('change', key)"
    >
        <div data-slot="select" class="relative @md:max-w-96">
            <Trigger :choice="choice" :clears="clears && value !== null" @blur="emit('blur')">
                <ChosenValue :choice="choice" />
            </Trigger>
            <SelectClear v-if="clears">
                <template #render="{ props }"><ClearButton v-bind="props" /></template>
            </SelectClear>
        </div>
        <SelectContent :side="choice.side" :align-item-with-trigger="choice.side === undefined">
            <SelectOptions :choice="choice" :is-disabled="isDisabled" />
        </SelectContent>
    </Select>
</template>
