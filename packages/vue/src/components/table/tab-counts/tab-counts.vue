<script setup lang="ts">
import type { TableTab } from '@halogenhq/core';
import { Button } from '@/components/patterns/button';
import { useTranslator } from '@/lib/i18n';
import TabCount from './tab-count.vue';
import TabName from './tab-name.vue';

// The tabs' counts in figures, beside the list's chart. Each opens its tab, whose own trigger is on the list's card.
defineProps<{
    tabs: TableTab[];
    active: string | undefined;
    countLimit?: number | null;
    // What the tabs are of, such as "Posts".
    label: string;
}>();
defineEmits<{ tab: [name: string] }>();
const t = useTranslator();
</script>

<template>
    <div role="group" :aria-label="t('table.tabs', { label })" class="flex min-w-0 flex-1 @5xl/band:flex-col">
        <Button
            v-for="tab in tabs"
            :key="tab.name"
            variant="ghost"
            :aria-current="tab.name === active ? 'true' : undefined"
            class="h-14 min-w-0 flex-1 justify-between gap-3 rounded-none border-0 border-e border-border px-4 last:border-e-0 focus-visible:ring-ring focus-visible:ring-inset @5xl/band:h-auto @5xl/band:max-h-24 @5xl/band:w-full @5xl/band:border-e-0 @5xl/band:border-b @5xl/band:last:border-b-0"
            @click="$emit('tab', tab.name)"
        >
            <TabName :tab="tab" />
            <TabCount :tab="tab" :count-limit="countLimit" />
        </Button>
    </div>
</template>
