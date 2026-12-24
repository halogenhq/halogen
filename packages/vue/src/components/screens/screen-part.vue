<script setup lang="ts">
import type { ScreenPartView } from '@halogenhq/core';
import { InfoIcon } from '@lucide/vue';
import { Alert, AlertDescription } from '@/components/ui/alert';
import ScreenDataPart from './screen-data-part.vue';
import ScreenText from './screen-text.vue';

const { part, index, place } = defineProps<{ part: ScreenPartView; index: number; place: 'page' | 'answer' }>();
</script>

<template>
    <ScreenText v-if="part.type === 'text'" :text="part.text ?? ''" />
    <!-- Part of the page from the start, so nothing announces it. -->
    <Alert v-else-if="part.type === 'notice'" role="note">
        <InfoIcon aria-hidden="true" />
        <AlertDescription>{{ part.text }}</AlertDescription>
    </Alert>
    <ScreenDataPart v-else :part="part" :index="index" :place="place" />
</template>
