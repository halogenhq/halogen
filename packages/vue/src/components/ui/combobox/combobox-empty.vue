<script setup lang="ts">
import { ComboboxEmpty as ComboboxEmptyPrimitive } from '@ui-sdk/vue/combobox';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();

const classes =
    'hidden w-full justify-center py-2 text-center text-sm text-muted-foreground group-data-empty/combobox-content:flex';
</script>

<template>
    <ComboboxEmptyPrimitive :class="cn(classes, className)">
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </ComboboxEmptyPrimitive>
</template>
