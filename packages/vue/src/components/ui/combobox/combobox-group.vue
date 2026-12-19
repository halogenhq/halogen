<script setup lang="ts">
import { ComboboxGroup as ComboboxGroupPrimitive } from '@ui-sdk/vue/combobox';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();
</script>

<template>
    <ComboboxGroupPrimitive :class="cn(className)">
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </ComboboxGroupPrimitive>
</template>
