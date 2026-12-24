<script setup lang="ts">
import { CircleCheckIcon, InfoIcon, Loader2Icon, OctagonXIcon, TriangleAlertIcon } from '@lucide/vue';

const { type } = defineProps<{ type: string | undefined }>();

const icons = new Map([
    ['success', { icon: CircleCheckIcon, class: undefined }],
    ['info', { icon: InfoIcon, class: undefined }],
    ['warning', { icon: TriangleAlertIcon, class: undefined }],
    ['error', { icon: OctagonXIcon, class: 'text-destructive' }],
    ['loading', { icon: Loader2Icon, class: 'animate-spin' }],
]);
</script>

<template>
    <span
        v-if="type && icons.has(type)"
        data-slot="toast-icon"
        class="shrink-0 [&_svg]:pointer-events-none [&_svg:not([class*='size-'])]:size-4"
    >
        <component :is="icons.get(type)?.icon" :class="icons.get(type)?.class" aria-hidden="true" />
    </span>
</template>
