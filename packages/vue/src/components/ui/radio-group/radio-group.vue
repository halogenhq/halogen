<script setup lang="ts">
import { RadioGroup as RadioGroupPrimitive } from '@ui-sdk/vue/radio';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();

const classes = 'grid w-full gap-2';
</script>

<template>
    <RadioGroupPrimitive :class="cn(classes, className)">
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </RadioGroupPrimitive>
</template>
