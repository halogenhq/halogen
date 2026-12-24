<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { PageActionsSlot } from '@/components/patterns/page-header';
import StickyActionBar from '@/components/patterns/sticky-action-bar.vue';

defineOptions({ inheritAttrs: false });

// The toasts rise above a `sticky` bar, which stays at the bottom of the window while the form runs past it. On a phone
// it holds the page's other actions too, behind their menu.
const { class: className } = defineProps<{
    sticky: boolean;
    // The card's of a `sticky` bar.
    class?: HTMLAttributes['class'];
}>();
</script>

<template>
    <StickyActionBar v-if="sticky" :class="className">
        <slot />
        <PageActionsSlot />
    </StickyActionBar>
    <div v-else class="flex flex-wrap items-center gap-2"><slot /></div>
</template>
