<script lang="ts">
// A card's facts sit closer than its sections.
const FACTS = 'gap-x-3 gap-y-4';
</script>

<script setup lang="ts">
import type { Component, ResponsiveCount } from '@halogenhq/core';
import { gridColumns } from '@halogenhq/core/grid';
import { computed } from 'vue';
import { GridLayout } from '@/components/fields/grid';
import { cn } from '@/lib/cn';
import type { InfolistContext } from './context';
import InfolistItems from './infolist-items.vue';

// A section's, a tab's and a step's components are laid out in the infolist's columns unless they set their own, and
// those of a grid, a group or a fieldset in its own (`isOwn`), a single one by default.
const { components, columns, isOwn, context } = defineProps<{
    components: Component[];
    columns?: ResponsiveCount;
    isOwn?: boolean;
    context: InfolistContext;
}>();
const own = computed(() =>
    isOwn || (columns && Object.keys(columns).length > 0) ? gridColumns(columns ?? {}) : undefined,
);
</script>

<template>
    <GridLayout :columns="own ?? context.columns" :class="cn(context.nested && FACTS)">
        <InfolistItems
            :components="components"
            :columns="own ?? context.columns"
            :fallback="own ? 1 : 'full'"
            :context="context"
        />
    </GridLayout>
</template>
