<script setup lang="ts">
import type { ActionGroup, DropdownPlacement } from '@halogenhq/core';
import { DropdownMenuContent } from '@/components/ui/dropdown-menu';

const { group } = defineProps<{ group: ActionGroup }>();
defineSlots<{ default?: (scope: { state: { payload?: unknown } }) => unknown }>();

function position(placement: DropdownPlacement | null | undefined) {
    const [side, align = 'center'] = (placement ?? 'bottom-end').split('-') as [
        'top' | 'bottom' | 'left' | 'right',
        'start' | 'end' | 'center' | undefined,
    ];
    return { side, align };
}
</script>

<template>
    <!--
        As wide as its longest label, rather than as its trigger, and aligned at the start, whatever the place it opens
        from aligns, so its sections' labels line up with their items.
    -->
    <DropdownMenuContent
        v-bind="position(group.dropdownPlacement)"
        class="w-max! max-w-(--available-width) text-start"
        :style="group.maxHeight ? { maxHeight: `min(${group.maxHeight}px, var(--available-height))` } : undefined"
    >
        <template #default="scope"><slot v-bind="scope" /></template>
    </DropdownMenuContent>
</template>
