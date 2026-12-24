<script setup lang="ts">
import { MoreHorizontalIcon } from '@lucide/vue';
import { computed, type ComponentPublicInstance } from 'vue';
import { Button } from '@/components/patterns/button';
import type { RowState } from '@/components/table/data-table-cells';
import { DropdownMenuTrigger } from '@/components/ui/dropdown-menu';
import { cn } from '@/lib/cn';
import { elementOf } from '@/lib/element-of';
import { useTranslator } from '@/lib/i18n';
import type { CardMenuController } from './controller';

const { state } = defineProps<{
    state: RowState;
    controller: CardMenuController;
    // Whether the menu would hold Select alone, which only a finger is offered, until a card is selected.
    selectsOnly: boolean;
}>();
const t = useTranslator();
const trigger: { current: HTMLElement | null } = { current: null };
const setTrigger = (drawn: ComponentPublicInstance | Element | null) => (trigger.current = elementOf(drawn));
const payload = computed(() => ({ key: state.key, trigger }));
</script>

<template>
    <DropdownMenuTrigger :ref="setTrigger" :controller="controller" :payload="payload">
        <template #render="{ props, children }">
            <Button
                variant="ghost"
                size="icon-xs"
                v-bind="props"
                :aria-label="t('table.actions.open_for', { title: state.title })"
                :class="cn(selectsOnly && 'group-data-selecting/board:invisible pointer-fine:hidden')"
            >
                <component :is="children" />
            </Button>
        </template>
        <MoreHorizontalIcon aria-hidden="true" class="size-4" />
    </DropdownMenuTrigger>
</template>
