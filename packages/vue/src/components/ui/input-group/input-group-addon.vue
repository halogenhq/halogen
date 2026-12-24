<script lang="ts">
import { cva, type VariantProps } from 'class-variance-authority';

const inputGroupAddonVariants = cva(
    "flex h-auto cursor-text items-center justify-center gap-2 py-1.5 text-sm font-medium text-muted-foreground select-none group-data-[disabled=true]/input-group:opacity-50 [&>kbd]:rounded-[calc(var(--radius)-5px)] [&>svg:not([class*='size-'])]:size-4",
    {
        variants: {
            align: {
                'inline-start': 'order-first ps-2 has-[>button]:ms-[-0.3rem] has-[>kbd]:ms-[-0.15rem]',
                'inline-end': 'order-last pe-2 has-[>button]:me-[-0.3rem] has-[>kbd]:me-[-0.15rem]',
                'block-start':
                    'order-first w-full justify-start px-2.5 pt-2 group-has-[>input]/input-group:pt-2 [.border-b]:pb-2',
                'block-end':
                    'order-last w-full justify-start px-2.5 pb-2 group-has-[>input]/input-group:pb-2 [.border-t]:pt-2',
            },
        },
        defaultVariants: {
            align: 'inline-start',
        },
    },
);

type InputGroupAddonVariants = VariantProps<typeof inputGroupAddonVariants>;
</script>

<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { align = 'inline-start', class: className } = defineProps<{
    align?: InputGroupAddonVariants['align'];
    class?: HTMLAttributes['class'];
}>();

function focusInput(event: MouseEvent) {
    const target = event.target as HTMLElement;
    if (target.closest('button')) {
        return;
    }
    const addon = event.currentTarget as HTMLElement;
    // Popups render in place, so clicks inside one opened from this addon bubble here. Leave them to the popup.
    const popup = target.closest('[popover]');
    if (popup && addon.contains(popup)) {
        return;
    }
    addon.parentElement?.querySelector('input')?.focus();
}
</script>

<template>
    <div
        role="group"
        data-slot="input-group-addon"
        :data-align="align"
        :class="cn(inputGroupAddonVariants({ align }), className)"
        @click="focusInput"
    >
        <slot />
    </div>
</template>
