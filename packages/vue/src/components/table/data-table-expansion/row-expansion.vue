<script setup lang="ts">
import type { EntryStates, Infolist } from '@halogenhq/core';
import InfolistRenderer from '@/components/infolist-renderer.vue';
import { Skeleton } from '@/components/ui/skeleton';
import { useJson } from '@/lib/http';
import { useTranslator } from '@/lib/i18n';

// The entries' states load from the record's `expansion` endpoint as the row expands, which leaves the page as it is.
const { url, recordKey } = defineProps<{
    id: string;
    infolist: Infolist;
    // The list's resource, under which the record's `expansion` answers the row's entries.
    url: string;
    recordKey: string;
    title: string;
}>();
const t = useTranslator();
const { data: states, error } = useJson<EntryStates>(() => `${url}/${encodeURIComponent(recordKey)}/expansion`);
</script>

<template>
    <div
        :id="id"
        data-without-click=""
        class="px-4 py-4 whitespace-normal group-data-[slot=item]/card:px-0 group-data-[slot=item]/card:pb-1"
    >
        <InfolistRenderer v-if="states" :infolist="infolist" :record="states.values" :entry-urls="states.urls" />
        <p v-else-if="error !== undefined" role="alert" class="text-sm text-muted-foreground">
            {{ t('table.expand.failed') }}
        </p>
        <div v-else role="status" :aria-label="t('table.expand.loading', { title })" class="flex flex-col gap-2">
            <Skeleton class="h-4 w-1/4" />
            <Skeleton class="h-4 w-3/4" />
        </div>
    </div>
</template>
