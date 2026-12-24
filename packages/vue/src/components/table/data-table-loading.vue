<script setup lang="ts">
import type { Resource } from '@halogenhq/core';
import { showsCards } from '@halogenhq/core/table';
import { computed } from 'vue';
import { SKELETON_ROWS } from '@/components/table/data-table-grid/skeleton';
import CardsLoading from '@/components/table/list-cards/cards-loading.vue';
import { Skeleton } from '@/components/ui/skeleton';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { useIsBelow } from '@/lib/use-breakpoint';

const { resource } = defineProps<{ resource: Resource }>();
const t = useTranslator();
const narrow = useIsBelow('sm');
const label = computed(() => t('table.loading', { label: resource.pluralModelLabel }));
const columns = computed(() => Math.min(Math.max(resource.table.columns.length, 1), 4));
</script>

<template>
    <CardsLoading v-if="showsCards(resource, narrow)" :label="label" />
    <div
        v-else
        role="status"
        :data-halogen-density="resource.table.density ?? 'compact'"
        class="flex flex-col divide-y overflow-hidden rounded-xl border bg-card"
    >
        <span class="sr-only">{{ label }}</span>
        <div
            v-for="row in SKELETON_ROWS + 1"
            :key="row"
            aria-hidden="true"
            :class="
                cn(
                    'flex items-center gap-4 px-4',
                    resource.table.density === 'comfortable' ? 'h-12' : 'h-10',
                    row === 1 && 'bg-muted',
                )
            "
        >
            <Skeleton v-for="column in columns" :key="column" class="h-4 flex-1" />
        </div>
    </div>
</template>
