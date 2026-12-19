<script setup lang="ts">
import { ToastAction as ToastActionPrimitive } from '@ui-sdk/vue/toast';
import type { HTMLAttributes } from 'vue';
import Button from '@/components/ui/button.vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();
</script>

<template>
    <ToastActionPrimitive :class="cn('shrink-0', className)">
        <template #render="{ props, children }">
            <Button variant="outline" size="sm" v-bind="props"><component :is="children" /></Button>
        </template>
    </ToastActionPrimitive>
</template>
