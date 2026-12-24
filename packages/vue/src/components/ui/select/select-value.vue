<script setup lang="ts">
import { SelectValue as SelectValuePrimitive } from '@ui-sdk/vue/select';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();

const classes = 'flex flex-1 text-start';
</script>

<template>
    <SelectValuePrimitive :class="cn(classes, className)">
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </SelectValuePrimitive>
</template>
