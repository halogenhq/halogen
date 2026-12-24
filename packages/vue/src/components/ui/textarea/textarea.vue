<script setup lang="ts">
import { computed, ref, type HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';

const { defaultValue, class: className } = defineProps<{ defaultValue?: string; class?: HTMLAttributes['class'] }>();
const model = defineModel<string>();
const own = ref(defaultValue);
const text = computed({
    get: () => model.value ?? own.value,
    set: (value) => {
        own.value = value;
        model.value = value;
    },
});

const classes =
    'flex field-sizing-content min-h-16 w-full rounded-lg border border-input bg-transparent px-2.5 py-2 text-base transition-colors outline-none placeholder:text-muted-foreground focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50 disabled:cursor-not-allowed disabled:bg-input/50 disabled:opacity-50 aria-invalid:border-destructive aria-invalid:ring-3 aria-invalid:ring-destructive/20 md:text-sm dark:bg-input/30 dark:disabled:bg-input/80 dark:aria-invalid:border-destructive/50 dark:aria-invalid:ring-destructive/40';
</script>

<template>
    <textarea v-model="text" data-slot="textarea" :class="cn(classes, className)" />
</template>
