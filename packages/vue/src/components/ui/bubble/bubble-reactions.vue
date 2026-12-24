<script lang="ts">
import { cva, type VariantProps } from 'class-variance-authority';

export const bubbleReactionsVariants = cva(
    'absolute z-10 flex w-fit shrink-0 items-center justify-center gap-1 rounded-full bg-muted px-1.5 py-0.5 text-sm ring-3 ring-card has-[button]:p-0',
    {
        variants: {
            side: {
                top: 'top-0 -translate-y-3/4',
                bottom: 'bottom-0 translate-y-3/4',
            },
            align: {
                start: 'start-3',
                end: 'end-3',
            },
        },
        defaultVariants: {
            side: 'bottom',
            align: 'end',
        },
    },
);

type BubbleReactionsVariants = VariantProps<typeof bubbleReactionsVariants>;
</script>

<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const {
    side = 'bottom',
    align = 'end',
    class: className,
} = defineProps<{
    side?: BubbleReactionsVariants['side'];
    align?: BubbleReactionsVariants['align'];
    class?: HTMLAttributes['class'];
}>();
</script>

<template>
    <div
        data-slot="bubble-reactions"
        :data-align="align"
        :data-side="side"
        :class="cn(bubbleReactionsVariants({ side, align }), className)"
    >
        <slot />
    </div>
</template>
