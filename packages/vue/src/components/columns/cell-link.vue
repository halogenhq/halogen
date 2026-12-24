<script setup lang="ts">
import type { Component } from 'vue';

// Draws its content alone, or in the `link` slot where the cell has one, which places the content where it wants it.
const slots = defineSlots<{ default: () => unknown; link?: (scope: { content: Component }) => unknown }>();

const Content = () => slots.default() as never;
</script>

<template>
    <slot name="link" :content="Content"><Content /></slot>
</template>
