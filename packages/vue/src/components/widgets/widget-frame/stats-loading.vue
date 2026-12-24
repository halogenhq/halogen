<script setup lang="ts">
import { trim } from '@halogenhq/core';
import { Skeleton } from '@/components/ui/skeleton';
import { useTranslator } from '@/lib/i18n';
import StatsCard from './stats-card.vue';

// As high as a row of figures with a line under each, since only the data says how many there are.
defineProps<{ heading?: string | null; headingAs?: 'h2' | 'h5'; description?: string | null }>();
const t = useTranslator();
</script>

<template>
    <div role="status" :aria-label="trim(t('widgets.loading', { heading: heading ?? '' }))" class="@container">
        <StatsCard :heading="heading" :heading-as="headingAs" :description="description">
            <Skeleton class="mx-3 mt-2.5 mb-3 h-20 @2xl:mx-4 @2xl:mt-3 @2xl:mb-4 @2xl:h-21" />
        </StatsCard>
    </div>
</template>
