<script setup lang="ts">
import { Separator } from '@/components/ui/separator';
import type { SeparatorOrientation } from '@ui-sdk/vue/separator';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { orientation = 'vertical', class: className } = defineProps<{
    orientation?: SeparatorOrientation;
    class?: HTMLAttributes['class'];
}>();

const classes =
    'relative self-stretch bg-input data-horizontal:mx-px data-horizontal:w-auto data-vertical:my-px data-vertical:h-auto';
</script>

<template>
    <Separator data-slot="button-group-separator" :orientation="orientation" :class="cn(classes, className)"
        ><slot
    /></Separator>
</template>
