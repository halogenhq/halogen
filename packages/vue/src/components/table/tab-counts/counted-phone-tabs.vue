<script setup lang="ts">
import type { TableTab } from '@halogenhq/core';
import { TabsList, TabsTrigger } from '@/components/ui/tabs';
import { useTranslator } from '@/lib/i18n';
import TabCount from './tab-count.vue';
import TabName from './tab-name.vue';

// The same figures as a phone's tabs, in place of a row of them on the list's card.
defineProps<{ tabs: TableTab[]; countLimit?: number | null; label: string }>();
const t = useTranslator();
</script>

<template>
    <TabsList
        variant="line"
        data-halogen-tabs=""
        :aria-label="t('table.tabs', { label })"
        class="grid! h-auto! w-full auto-cols-[minmax(max-content,1fr)] grid-flow-col justify-start gap-0 overflow-x-auto p-0"
    >
        <TabsTrigger
            v-for="tab in tabs"
            :key="tab.name"
            :value="tab.name"
            :data-halogen-tab="tab.name"
            class="h-18 w-full min-w-28 flex-col-reverse items-start gap-1 rounded-none border-0 border-e border-e-border px-3 text-xs last:border-e-0 focus-visible:ring-ring focus-visible:ring-inset after:inset-x-0 after:bottom-0 after:h-0.75"
        >
            <TabName :tab="tab" />
            <TabCount :tab="tab" :count-limit="countLimit" />
        </TabsTrigger>
    </TabsList>
</template>
