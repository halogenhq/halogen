<script setup lang="ts">
import {
    CommandGroup as CommandGroupPrimitive,
    CommandGroupLabel as CommandGroupLabelPrimitive,
} from '@ui-sdk/vue/command';
import type { HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { heading, class: className } = defineProps<{
    heading?: string | null;
    class?: HTMLAttributes['class'];
}>();

const classes =
    'overflow-hidden p-1 text-foreground **:[[cmdk-group-heading]]:px-2 **:[[cmdk-group-heading]]:py-1.5 **:[[cmdk-group-heading]]:text-xs **:[[cmdk-group-heading]]:font-medium **:[[cmdk-group-heading]]:text-muted-foreground';
// The classes style the heading by this attribute, which a template can't type on a part.
const headingAttributes = { 'cmdk-group-heading': '' };
</script>

<template>
    <CommandGroupPrimitive :class="cn(classes, className)">
        <template v-if="$slots.render" #render="scope">
            <slot name="render" v-bind="scope" />
        </template>
        <CommandGroupLabelPrimitive v-if="heading" v-bind="headingAttributes">{{ heading }}</CommandGroupLabelPrimitive>
        <slot />
    </CommandGroupPrimitive>
</template>
