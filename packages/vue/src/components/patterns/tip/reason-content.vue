<script setup lang="ts">
import { PopoverContent } from '@/components/ui/popover';
</script>

<template>
    <PopoverContent side="top" initial-focus="none" class="w-auto max-w-xs px-2 py-1 text-xs">
        <template #default="scope"><slot v-bind="scope" /></template>
    </PopoverContent>
</template>
