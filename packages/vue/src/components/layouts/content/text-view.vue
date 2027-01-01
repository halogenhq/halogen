<script setup lang="ts">
import { textColor, type TextPrime } from '@halogenhq/core';
import { cn } from '@/lib/cn';

defineProps<{ component: TextPrime }>();
</script>

<template>
    <p :class="cn('text-sm', textColor(component.color))">{{ component.content }}</p>
</template>
