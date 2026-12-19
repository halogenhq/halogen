<script lang="ts">
import { cva, type VariantProps } from 'class-variance-authority';
import type { buttonVariants } from '@/components/ui/button.vue';

const inputGroupButtonVariants = cva('flex items-center gap-2 text-sm shadow-none', {
    variants: {
        size: {
            xs: "h-6 gap-1 rounded-[calc(var(--radius)-3px)] px-1.5 [&>svg:not([class*='size-'])]:size-3.5",
            sm: '',
            'icon-xs': 'size-6 rounded-[calc(var(--radius)-3px)] p-0 has-[>svg]:p-0',
            'icon-sm': 'size-8 p-0 has-[>svg]:p-0',
        },
    },
    defaultVariants: {
        size: 'xs',
    },
});

type InputGroupButtonVariants = VariantProps<typeof inputGroupButtonVariants>;
type ButtonVariants = VariantProps<typeof buttonVariants>;
</script>

<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import Button from '@/components/ui/button.vue';
import { cn } from '@/lib/cn';

const {
    type = 'button',
    variant = 'ghost',
    size = 'xs',
    class: className,
} = defineProps<{
    type?: 'button' | 'submit' | 'reset';
    variant?: ButtonVariants['variant'];
    size?: InputGroupButtonVariants['size'];
    class?: HTMLAttributes['class'];
}>();
</script>

<template>
    <Button
        :type="type"
        :data-size="size"
        :variant="variant"
        :class="cn(inputGroupButtonVariants({ size }), className)"
    >
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </Button>
</template>
