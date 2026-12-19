<script setup lang="ts">
import { Comment, computed, Fragment, Text, type HTMLAttributes, type VNode } from 'vue';
import { cn } from '@/lib/cn';

const { errors, class: className } = defineProps<{
    errors?: Array<{ message?: string } | undefined>;
    class?: HTMLAttributes['class'];
}>();

const classes = 'text-sm font-normal text-destructive';
const listClasses = 'ms-4 flex list-disc flex-col gap-1';

const unique = computed(() => [...new Map(errors?.map((error) => [error?.message, error])).values()]);
const listed = computed(() => unique.value.length > 1 || !!unique.value[0]?.message);

// A slot is always given as a function, so `{{ error }}` without an error still renders an empty text.
function filled(nodes: VNode[] | undefined): boolean {
    return !!nodes?.some((node) =>
        node.type === Comment
            ? false
            : node.type === Text
              ? String(node.children).trim() !== ''
              : node.type === Fragment
                ? filled(node.children as VNode[])
                : true,
    );
}
</script>

<template>
    <div
        v-if="filled($slots.default?.()) || listed"
        role="alert"
        data-slot="field-error"
        :class="cn(classes, className)"
    >
        <slot v-if="filled($slots.default?.())" />
        <ul v-else-if="unique.length > 1" :class="listClasses">
            <template v-for="(error, index) in unique" :key="index">
                <li v-if="error?.message">{{ error.message }}</li>
            </template>
        </ul>
        <template v-else>{{ unique[0]?.message }}</template>
    </div>
</template>
