<script setup lang="ts">
import type { ActionGroup } from '@halogenhq/core';
import { menuPlacement } from '@halogenhq/core/action-items';
import { DropdownMenuContent } from '@/components/ui/dropdown-menu';

const { group } = defineProps<{ group: ActionGroup }>();
defineSlots<{ default?: (scope: { state: { payload?: unknown } }) => unknown }>();
</script>

<template>
    <!--
        As wide as its longest label, rather than as its trigger, and aligned at the start, whatever the place it opens
        from aligns, so its sections' labels line up with their items.
    -->
    <DropdownMenuContent
        v-bind="menuPlacement(group.dropdownPlacement)"
        class="w-max! max-w-(--available-width) text-start"
        :style="group.maxHeight ? { maxHeight: `min(${group.maxHeight}px, var(--available-height))` } : undefined"
    >
        <template #default="scope"><slot v-bind="scope" /></template>
    </DropdownMenuContent>
</template>
