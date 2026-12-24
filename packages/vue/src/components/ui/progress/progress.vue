<script setup lang="ts">
import { Progress as ProgressRoot } from '@ui-sdk/vue/progress';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';
import ProgressIndicator from './progress-indicator.vue';
import ProgressTrack from './progress-track.vue';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();
</script>

<template>
    <ProgressRoot data-slot="progress" :class="cn('flex flex-wrap gap-3', className)">
        <slot />
        <ProgressTrack>
            <ProgressIndicator />
        </ProgressTrack>
    </ProgressRoot>
</template>
