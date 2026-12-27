<script setup lang="ts">
import { Button, type ButtonSize, type ButtonVariant } from '@/components/patterns/button';

defineProps<{ name: string; variant: ButtonVariant; size: ButtonSize; disabled: boolean }>();
</script>

<template>
    <!-- The icon alone beside a phone's title. -->
    <Button
        :variant="variant"
        :size="size"
        :disabled="disabled"
        focusable-when-disabled
        class="aria-disabled:opacity-50 max-sm:aspect-square max-sm:px-0"
    >
        <slot />
        <span class="max-sm:sr-only">{{ name }}</span>
    </Button>
</template>
