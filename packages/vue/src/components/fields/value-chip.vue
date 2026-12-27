<script setup lang="ts">
import { ArrowLeftIcon, ArrowRightIcon } from '@lucide/vue';
import type { HTMLAttributes } from 'vue';
import ItemButton from '@/components/fields/item-button.vue';
import { SortableHandle, SortableItem } from '@/components/fields/sortable';
import ChipRemove from '@/components/patterns/chip-remove.vue';
import { ComboboxChip } from '@/components/ui/combobox';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

const {
    value,
    chosen,
    class: className,
} = defineProps<{
    value: string;
    // Every chip's value, in order.
    chosen: string[];
    name: string;
    removeLabel?: string;
    buttons?: boolean;
    // Those of the list's handles, in a list that reorders.
    instructions?: string;
    class?: HTMLAttributes['class'];
}>();
const emit = defineEmits<{ reorder: [keys: string[]] }>();
const t = useTranslator();

function move(by: number) {
    const next = chosen.filter((other) => other !== value);
    next.splice(chosen.indexOf(value) + by, 0, value);
    emit('reorder', next);
}
</script>

<template>
    <ComboboxChip
        :value="value"
        :show-remove="false"
        :class="cn('max-w-full min-w-0', className, instructions && 'ps-0')"
    >
        <template v-if="instructions" #render="{ props, children }">
            <SortableItem v-bind="props" :value="value"><component :is="children" /></SortableItem>
        </template>
        <SortableHandle v-if="instructions" :value="value" :label="name" :instructions="instructions" size="xs" />
        <span class="min-w-0 truncate"
            ><bdi><slot /></bdi
        ></span>
        <template v-if="instructions && buttons">
            <ItemButton
                size="icon-xs"
                :label="t('forms.fields.chips.move_back', { label: name })"
                :disabled="chosen[0] === value"
                @click="move(-1)"
            >
                <ArrowLeftIcon aria-hidden="true" class="rtl:rotate-180" />
            </ItemButton>
            <ItemButton
                size="icon-xs"
                :label="t('forms.fields.chips.move_forward', { label: name })"
                :disabled="chosen.at(-1) === value"
                @click="move(1)"
            >
                <ArrowRightIcon aria-hidden="true" class="rtl:rotate-180" />
            </ItemButton>
        </template>
        <ChipRemove v-if="removeLabel" :label="removeLabel" />
    </ComboboxChip>
</template>
