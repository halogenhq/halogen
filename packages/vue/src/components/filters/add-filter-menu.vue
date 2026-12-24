<script setup lang="ts">
import type { Filter } from '@halogenhq/core';
import { useTemplateRef, type ComponentPublicInstance } from 'vue';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuGroup,
    DropdownMenuItem,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { elementOf } from '@/lib/element-of';
import { useTranslator } from '@/lib/i18n';

const { filters, movesFocus } = defineProps<{
    filters: Filter[];
    // Whether what adding the filter opens takes the focus, rather than the button.
    movesFocus?: (filter: Filter) => boolean;
}>();
const emit = defineEmits<{ add: [name: string] }>();
defineSlots<{
    // The button, whose words the menu gives as `children`.
    trigger: (scope: { props: Record<string, unknown>; children: () => unknown }) => unknown;
}>();

const t = useTranslator();
const trigger = useTemplateRef<ComponentPublicInstance>('trigger');
const button = () => elementOf(trigger.value);
defineExpose({ focus: () => button()?.focus() });

// Escape and a click outside add nothing, so they give the focus back to the button.
let moves = false;
function add(filter: Filter) {
    moves = movesFocus?.(filter) ?? false;
    emit('add', filter.name);
}
</script>

<template>
    <DropdownMenu @open-change="(open: boolean) => open && (moves = false)">
        <DropdownMenuTrigger ref="trigger">
            <template #render="{ props, children }">
                <slot name="trigger" :props="props" :children="children" />
            </template>
            {{ t('table.filters.add') }}
        </DropdownMenuTrigger>
        <DropdownMenuContent align="start" :final-focus="() => (moves ? null : button())">
            <DropdownMenuGroup>
                <DropdownMenuItem v-for="filter in filters" :key="filter.name" @click="add(filter)">
                    {{ filter.label }}
                </DropdownMenuItem>
            </DropdownMenuGroup>
        </DropdownMenuContent>
    </DropdownMenu>
</template>
