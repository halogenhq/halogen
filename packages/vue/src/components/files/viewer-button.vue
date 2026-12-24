<script setup lang="ts">
import type { Component } from 'vue';
import { Button } from '@/components/patterns/button';
import { cn } from '@/lib/cn';

// Disabled for assistive technology alone, so that the focus stays on it.
defineProps<{ icon: Component; label: string; flips?: boolean; disabled?: boolean }>();
const emit = defineEmits<{ press: [] }>();
</script>

<template>
    <Button
        variant="outline"
        size="icon-sm"
        class="aria-disabled:opacity-50"
        :aria-label="label"
        :aria-disabled="disabled || undefined"
        @click="disabled || emit('press')"
    >
        <component :is="icon" aria-hidden="true" :class="cn(flips && 'rtl:-scale-x-100')" />
    </Button>
</template>
