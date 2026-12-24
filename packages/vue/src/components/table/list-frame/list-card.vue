<script setup lang="ts">
import { provide } from 'vue';
import { Card } from '@/components/ui/card';
import { LIST_CARD } from './context';

// It cuts its corners without a scroll of its own, which would hold what sticks to the window.
defineProps<{
    // On a card that another part draws.
    isFlush?: boolean;
}>();
provide(LIST_CARD, true);
</script>

<template>
    <slot v-if="isFlush" />
    <Card v-else data-halogen-card="" class="gap-0 overflow-clip py-0"><slot /></Card>
</template>
