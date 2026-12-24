<script setup lang="ts">
import { ComboboxGroupLabel as ComboboxGroupLabelPrimitive } from '@ui-sdk/vue/combobox';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();

const classes = 'px-2 py-1.5 text-xs text-muted-foreground';
</script>

<template>
    <ComboboxGroupLabelPrimitive :class="cn(classes, className)">
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </ComboboxGroupLabelPrimitive>
</template>
