<script setup lang="ts">
import type { HeadingLevel } from '@/components/table/list-frame';
import { cn } from '@/lib/cn';
import GroupTitle from './group-title.vue';

defineProps<{
    title: string;
    collapsible: boolean;
    collapsed: boolean;
    level: HeadingLevel;
    // From edge to edge of the list's card, between ruled records.
    isBand?: boolean;
}>();
defineEmits<{ toggle: [] }>();
// At the heading's end, for a group that is collapsed or sums up a single column.
defineSlots<{ summary?: () => unknown }>();
</script>

<template>
    <div
        data-group-row=""
        :class="
            cn(
                'flex flex-wrap items-center gap-x-3 gap-y-0.5 bg-muted py-1 text-sm',
                isBand ? 'min-h-10 border-b px-4' : 'min-h-8 rounded-md px-3',
            )
        "
    >
        <component :is="level" class="min-w-0">
            <GroupTitle :title="title" :collapsible="collapsible" :collapsed="collapsed" @toggle="$emit('toggle')" />
        </component>
        <slot name="summary" />
    </div>
</template>
