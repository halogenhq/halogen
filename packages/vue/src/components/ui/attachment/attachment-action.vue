<script setup lang="ts">
import { Button, type ButtonVariants } from '@/components/ui/button';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const {
    variant = 'ghost',
    size = 'icon-xs',
    class: className,
} = defineProps<{
    variant?: ButtonVariants['variant'];
    size?: ButtonVariants['size'];
    class?: HTMLAttributes['class'];
}>();
</script>

<template>
    <Button data-slot="attachment-action" :variant="variant" :size="size" :class="cn(className)"><slot /></Button>
</template>
