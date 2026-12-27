<script setup lang="ts">
import type { SectionVariant } from './context';
import SectionCard from './section-card.vue';

// Sets the header and the body in one card, or on the page, where the body draws its own card or, `beside` a form's, stands
// in that one.
const { onPage, beside, aside, variant, secondary } = defineProps<{
    onPage: boolean;
    beside: boolean;
    aside: boolean;
    variant: SectionVariant;
    secondary: boolean;
}>();
defineSlots<{ default?: () => unknown; footer?: () => unknown }>();
</script>

<template>
    <div
        v-if="beside"
        class="grid gap-x-6 gap-y-4 text-sm [--card-spacing:0px] @3xl:grid-cols-[minmax(12rem,1fr)_minmax(0,48rem)] @3xl:[--card-spacing:--spacing(4)]"
    >
        <slot />
        <div v-if="$slots.footer" class="flex flex-wrap items-center gap-2 px-(--card-spacing) @3xl:col-start-2">
            <slot name="footer" />
        </div>
    </div>
    <div v-else-if="onPage" class="grid gap-x-6 gap-y-3 @3xl:grid-cols-[minmax(12rem,1fr)_minmax(0,48rem)]">
        <slot />
    </div>
    <SectionCard v-else :variant="variant" :class="secondary && 'bg-muted'">
        <div v-if="aside" class="grid gap-4 @3xl:grid-cols-[minmax(12rem,1fr)_minmax(0,2fr)]">
            <slot />
        </div>
        <slot v-else />
        <template v-if="$slots.footer" #footer><slot name="footer" /></template>
    </SectionCard>
</template>
