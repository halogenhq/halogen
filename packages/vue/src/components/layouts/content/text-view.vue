<script setup lang="ts">
import type { TextPrime } from '@halogenhq/core';
import { cn } from '@/lib/cn';
import { textColor } from './text-color';

defineProps<{ component: TextPrime }>();
</script>

<template>
    <p :class="cn('text-sm', textColor(component.color))">{{ component.content }}</p>
</template>
