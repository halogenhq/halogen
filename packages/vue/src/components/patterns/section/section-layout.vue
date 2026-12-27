<script setup lang="ts">
import type { SectionVariant } from './context';
import SectionCard from './section-card.vue';

// Sets the header and the body in one card, or on the page, where the body draws its own card.
const { onPage, aside, variant, secondary } = defineProps<{
    onPage: boolean;
    aside: boolean;
    variant: SectionVariant;
    secondary: boolean;
}>();
defineSlots<{ default?: () => unknown; footer?: () => unknown }>();
</script>

<template>
    <div v-if="onPage" class="grid gap-x-6 gap-y-3 @3xl:grid-cols-[minmax(12rem,1fr)_minmax(0,48rem)]"><slot /></div>
    <SectionCard v-else :variant="variant" :class="secondary && 'bg-muted'">
        <div v-if="aside" class="grid gap-x-6 gap-y-4 @min-[46rem]:grid-cols-[minmax(12rem,1fr)_minmax(0,46rem)]">
            <slot />
        </div>
        <slot v-else />
        <template v-if="$slots.footer" #footer><slot name="footer" /></template>
    </SectionCard>
</template>
