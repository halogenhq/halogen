<script setup lang="ts">
import { SelectGroupLabel as SelectGroupLabelPrimitive } from '@ui-sdk/vue/select';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();

const classes = 'px-1.5 py-1 text-xs text-muted-foreground';
</script>

<template>
    <SelectGroupLabelPrimitive :class="cn(classes, className)">
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </SelectGroupLabelPrimitive>
</template>
