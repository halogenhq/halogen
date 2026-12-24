<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { Card, CardFooter } from '@/components/ui/card';
import { cn } from '@/lib/cn';
import { useInCard, type SectionVariant } from './context';

// The registry's card, or the content alone in a `flat` section and inside a card, whose surface and inset it keeps. Its
// overflow shows, since a rich editor's toolbar inside it sticks to the window. A footer in a card inside this one
// would take this one's bottom inset, so it keeps its own.
const { variant = 'card', class: className } = defineProps<{
    variant?: SectionVariant;
    class?: HTMLAttributes['class'];
}>();
defineSlots<{ default?: () => unknown; footer?: () => unknown }>();
const inCard = useInCard();
</script>

<template>
    <div v-if="inCard || variant === 'flat'" class="flex min-w-0 flex-col gap-4 text-sm [--card-spacing:0px]">
        <slot />
        <div v-if="$slots.footer" class="flex flex-wrap items-center gap-2"><slot name="footer" /></div>
    </div>
    <Card
        v-else
        data-halogen-card=""
        :size="variant === 'compact' ? 'sm' : 'default'"
        :class="cn('overflow-visible', !$slots.footer && 'has-data-[slot=card-footer]:pb-(--card-spacing)', className)"
    >
        <slot />
        <CardFooter v-if="$slots.footer" class="flex-wrap gap-2"><slot name="footer" /></CardFooter>
    </Card>
</template>
