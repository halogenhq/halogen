<script setup lang="ts">
import Spinner from '@/components/patterns/spinner.vue';
import { cn } from '@/lib/cn';

const { pending } = defineProps<{ pending: boolean }>();
</script>

<template>
    <!-- The label stays in place under the spinner, unseen, so the button keeps its width and its accessible name. -->
    <Spinner v-if="pending" class="absolute inset-0 m-auto" />
    <span :class="cn('inline-flex items-center gap-[inherit]', pending && 'opacity-0')"><slot /></span>
</template>
