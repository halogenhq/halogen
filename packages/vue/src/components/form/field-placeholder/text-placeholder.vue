<script setup lang="ts">
import { richTextLines } from '@halogenhq/core';
import type { FieldValue } from '@/components/fields/props';

// The room of a rich editor's text, in its type.
defineProps<{ value: FieldValue }>();
</script>

<template>
    <div aria-hidden="true" class="invisible rich-content px-2.5 py-2 max-md:text-base/relaxed">
        <component :is="line.tag" v-for="(line, index) in richTextLines(value)" :key="index">{{ line.text }}</component>
    </div>
</template>
