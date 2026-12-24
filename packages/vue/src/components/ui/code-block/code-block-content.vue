<script setup lang="ts">
import { computed, type HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';
import CodeBlockLine from './code-block-line.vue';

// Text to number by line; a slot holds lines that are marked up already.
const {
    code = undefined,
    wrap = false,
    lineNumbers = false,
    startLine = 1,
    class: className,
} = defineProps<{
    code?: string;
    wrap?: boolean;
    lineNumbers?: boolean;
    startLine?: number;
    class?: HTMLAttributes['class'];
}>();

const lines = computed(() => (lineNumbers ? code?.replace(/\n$/, '').split('\n') : undefined));

const classes =
    'min-h-0 min-w-0 scroll-fade-x scrollbar-thin overflow-auto px-3 py-3 text-start font-mono leading-relaxed outline-none group-has-data-[slot=code-block-footer]/code-block:pb-2 group-has-data-[slot=code-block-header]/code-block:pt-2 group-data-[size=sm]/code-block:px-2.5 group-data-[size=sm]/code-block:py-2.5 group-data-[size=sm]/code-block:group-has-data-[slot=code-block-header]/code-block:pt-1.5 data-wrap:scroll-fade-y data-wrap:wrap-break-word data-wrap:whitespace-pre-wrap';
const codeClasses = 'grid min-h-lh min-w-max content-start in-data-numbered:grid-cols-[auto_1fr] in-data-wrap:min-w-0';
</script>

<template>
    <pre
        data-slot="code-block-content"
        :data-wrap="wrap || undefined"
        :data-numbered="lineNumbers || undefined"
        dir="ltr"
        tabindex="0"
        :style="{ counterReset: `line ${startLine - 1}` }"
        :class="cn(classes, className)"
    ><code data-slot="code-block-code" :class="codeClasses"><slot><template v-if="lines"><CodeBlockLine v-for="(line, index) in lines" :key="index" :text="line" /></template><template v-else>{{ code }}</template></slot></code></pre>
</template>
