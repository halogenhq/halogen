<script setup lang="ts" generic="T extends string">
import { Toolbar, ToolbarSeparator } from '@ui-sdk/vue/toolbar';
import { SharedTips } from '@/components/patterns/tip';

// UI SDK's toolbar is one tab stop, the tool last focused.
defineProps<{ groups: T[][]; label: string }>();
defineSlots<{ tool: (scope: { tool: T }) => unknown }>();
</script>

<template>
    <SharedTips>
        <Toolbar :aria-label="label" class="flex flex-wrap items-center gap-x-0.5 gap-y-1">
            <template v-for="(group, index) in groups" :key="index">
                <ToolbarSeparator v-if="index > 0" class="mx-0.5 w-px self-stretch bg-border" />
                <template v-for="tool in group" :key="tool"><slot name="tool" :tool="tool" /></template>
            </template>
        </Toolbar>
    </SharedTips>
</template>
