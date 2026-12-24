<script setup lang="ts">
import { useLoading } from '@/lib/loading';

// In a boundary's fallback, and beside anything else that waits for its code outside a boundary.
useLoading();
</script>

<template>
    <slot />
</template>
