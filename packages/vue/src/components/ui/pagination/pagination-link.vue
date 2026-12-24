<script setup lang="ts">
import { mergeProps, type HTMLAttributes } from 'vue';
import { Button, type ButtonVariants } from '@/components/ui/button';
import { cn } from '@/lib/cn';

defineOptions({ inheritAttrs: false });

const {
    isActive = undefined,
    size = 'icon',
    class: className,
} = defineProps<{
    isActive?: boolean;
    size?: ButtonVariants['size'];
    class?: HTMLAttributes['class'];
}>();
</script>

<template>
    <Button :variant="isActive ? 'outline' : 'ghost'" :size="size" :class="cn(className)">
        <template #render="{ props, children }">
            <a
                v-bind="mergeProps(props, $attrs)"
                :aria-current="isActive ? 'page' : undefined"
                data-slot="pagination-link"
                :data-active="isActive"
                ><component :is="children"
            /></a>
        </template>
        <slot />
    </Button>
</template>
