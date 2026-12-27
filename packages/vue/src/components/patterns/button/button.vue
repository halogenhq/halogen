<script lang="ts">
import type { HTMLAttributes } from 'vue';
import type { ButtonVariants } from '@/components/ui/button';

export type ButtonVariant = NonNullable<ButtonVariants['variant']>;
export type ButtonSize = NonNullable<ButtonVariants['size']>;

export interface ButtonProps {
    variant?: ButtonVariant;
    size?: ButtonSize;
    // Whether what the button started still runs. It is disabled then, and keeps its focus, its width and its name.
    pending?: boolean;
    disabled?: boolean;
    class?: HTMLAttributes['class'];
}

// The registry fills an open ghost trigger, as a menu's. A disclosure's toggle, which opens in place and most often starts
// open, would read as pressed.
const DISCLOSURE = 'not-hover:not-[[aria-haspopup]]:aria-expanded:bg-transparent';

// The registry fades `:disabled` alone, which a button that keeps its focus isn't. A pending one shows its spinner.
const DISABLED = 'data-disabled:cursor-not-allowed data-disabled:opacity-50';
</script>

<script setup lang="ts">
import { Button as RegistryButton } from '@/components/ui/button';
import { cn } from '@/lib/cn';
import PendingLabel from './pending-label.vue';

// The registry's button with a pending state. A link takes the primary that reads as text, which a panel's own light
// primary isn't, and `data-size` is what a coarse pointer sizes it by (core's `controls.css`). The registry's
// `transition-all` would animate the `visibility` that a toolbar hides it by.
const { variant, size = 'default', pending = undefined, disabled, class: className } = defineProps<ButtonProps>();
</script>

<template>
    <RegistryButton
        :variant="variant"
        :size="size"
        :data-size="size"
        :class="
            cn(
                'transition',
                variant === 'link' && 'text-primary-text',
                variant === 'ghost' && DISCLOSURE,
                !pending && DISABLED,
                className,
            )
        "
        :disabled="pending || disabled"
        :focusable-when-disabled="pending"
        :aria-busy="pending || undefined"
    >
        <template v-if="$slots.render" #render="scope">
            <slot name="render" v-bind="scope" />
        </template>
        <template #default="scope">
            <PendingLabel v-if="pending !== undefined" :pending="pending"><slot v-bind="scope" /></PendingLabel>
            <slot v-else v-bind="scope" />
        </template>
    </RegistryButton>
</template>
