<script setup lang="ts">
import { AlertDialogClose as AlertDialogClosePrimitive } from '@ui-sdk/vue/alert-dialog';
import type { VariantProps } from 'class-variance-authority';
import type { HTMLAttributes } from 'vue';
import Button, { type buttonVariants } from '@/components/ui/button.vue';
import { cn } from '@/lib/cn';

type ButtonVariants = VariantProps<typeof buttonVariants>;

const {
    variant = 'outline',
    size = 'default',
    class: className,
} = defineProps<{
    variant?: ButtonVariants['variant'];
    size?: ButtonVariants['size'];
    class?: HTMLAttributes['class'];
}>();
</script>

<template>
    <AlertDialogClosePrimitive :class="cn(className)">
        <template #render="scope">
            <slot name="render" v-bind="scope">
                <Button :variant="variant" :size="size" v-bind="scope.props"><component :is="scope.children" /></Button>
            </slot>
        </template>
        <template #default="scope">
            <slot v-bind="scope" />
        </template>
    </AlertDialogClosePrimitive>
</template>
