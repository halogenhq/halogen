<script setup lang="ts">
import type { RecordView as View } from '@halogenhq/core';
import RecordView from '@/components/record-view.vue';
import { Skeleton } from '@/components/ui/skeleton';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

const { view, heading } = defineProps<{ view?: View; heading: string }>();
const t = useTranslator();
</script>

<template>
    <div :aria-busy="!view || undefined">
        <RecordView v-if="view" v-bind="view" :fills-page="false" />
        <template v-else>
            <span class="sr-only">{{ t('actions.modal.loading', { label: heading }) }}</span>
            <!-- The page of the list doesn't hold the record's entries, so a few stand for them. -->
            <div aria-hidden="true" class="flex flex-col gap-6">
                <div v-for="width in ['w-1/2', 'w-3/4', 'w-1/3', 'w-2/3']" :key="width" class="flex flex-col gap-1">
                    <Skeleton class="h-4 w-20" />
                    <Skeleton :class="cn('h-5', width)" />
                </div>
            </div>
        </template>
    </div>
</template>
