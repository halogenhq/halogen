<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { Input } from '@/components/ui/input';
import { cn } from '@/lib/cn';

const { class: className } = defineProps<{ class?: HTMLAttributes['class'] }>();

const classes =
    'flex-1 rounded-none border-0 bg-transparent shadow-none ring-0 focus-visible:ring-0 disabled:bg-transparent disabled:opacity-100 aria-invalid:ring-0 dark:bg-transparent dark:disabled:bg-transparent';
</script>

<template>
    <Input :class="cn(classes, className)">
        <template #render="scope">
            <slot v-if="$slots.render" name="render" v-bind="scope" />
            <!-- The group's focus and invalid styles find its control by this slot. -->
            <input v-else v-bind="scope.props" data-slot="input-group-control" />
        </template>
    </Input>
</template>
