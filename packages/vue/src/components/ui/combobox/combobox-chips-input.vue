<script setup lang="ts">
import { ComboboxInput as ComboboxInputPrimitive } from '@ui-sdk/vue/combobox';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();

const classes = 'min-w-16 flex-1 outline-none';
</script>

<template>
    <ComboboxInputPrimitive :class="cn(classes, className)">
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </ComboboxInputPrimitive>
</template>
