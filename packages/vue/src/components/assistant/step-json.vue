<script setup lang="ts">
import { CodeBlock, CodeBlockContent, CodeBlockHeader, CodeBlockTitle } from '@/components/ui/code-block';

const { title, value } = defineProps<{ title: string; value: string }>();
</script>

<template>
    <CodeBlock size="sm">
        <CodeBlockHeader>
            <CodeBlockTitle>{{ title }}</CodeBlockTitle>
        </CodeBlockHeader>
        <CodeBlockContent wrap role="group" :aria-label="title" class="max-h-64" :code="value" />
    </CodeBlock>
</template>
