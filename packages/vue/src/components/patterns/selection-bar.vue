<script setup lang="ts" generic="Item extends ToolbarItem">
import { XIcon } from '@lucide/vue';
import { announce } from '@ui-sdk/core';
import { onMounted, type HTMLAttributes } from 'vue';
import { Button } from '@/components/patterns/button';
import { Toolbar, type ToolbarItem } from '@/components/patterns/toolbar';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

const {
    count,
    label,
    selectAll,
    actions = [],
    class: className,
} = defineProps<{
    // Worded, such as "3 selected".
    count: string;
    label: string;
    // The label of the offer to select every match, without which there is none.
    selectAll?: string;
    // The toolbar's items, which its slots draw.
    actions?: Item[];
    class?: HTMLAttributes['class'];
}>();
defineEmits<{ selectAll: []; clear: [] }>();
defineSlots<{
    control?: (scope: { item: Item }) => unknown;
    menuItem?: (scope: { item: Item }) => unknown;
}>();
const t = useTranslator();
// A status that comes with its text says nothing. Its later changes speak for themselves.
onMounted(() => announce(count));
</script>

<template>
    <div role="region" :aria-label="label" :class="cn('flex min-w-0 items-center gap-2 text-sm', className)">
        <span role="status" class="min-w-0 truncate font-medium tabular-nums">{{ count }}</span>
        <Button v-if="selectAll" variant="link" size="sm" class="flex-none px-1" @click="$emit('selectAll')">
            {{ selectAll }}
        </Button>
        <Toolbar
            :items="actions"
            :label="t('table.actions.open_bulk')"
            size="sm"
            class="min-w-7 flex-1 justify-end gap-1"
        >
            <template #control="scope"><slot name="control" v-bind="scope" /></template>
            <template #menuItem="scope"><slot name="menuItem" v-bind="scope" /></template>
        </Toolbar>
        <Button
            variant="ghost"
            size="icon-sm"
            class="flex-none"
            :aria-label="t('table.selection.clear')"
            @click="$emit('clear')"
        >
            <XIcon aria-hidden="true" />
        </Button>
    </div>
</template>
