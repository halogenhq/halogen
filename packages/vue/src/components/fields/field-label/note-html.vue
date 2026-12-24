<script setup lang="ts">
// The server rendered it from Markdown and sanitized it.
defineProps<{ html: string }>();
</script>

<template>
    <span
        class="[&_a]:text-primary-text [&_a]:underline [&_a]:underline-offset-2 [&_code]:rounded [&_code]:bg-muted [&_code]:px-1 [&_code]:font-mono"
        v-html="html"
    />
</template>
