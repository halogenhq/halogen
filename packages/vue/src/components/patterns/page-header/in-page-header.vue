<script setup lang="ts">
import { provide } from 'vue';
import { IN_PAGE_HEADER } from './context';

provide(IN_PAGE_HEADER, true);
</script>

<template>
    <slot />
</template>
