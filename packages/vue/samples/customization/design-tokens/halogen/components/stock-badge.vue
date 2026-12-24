<script setup lang="ts">
import { colorClass, type Color, type CustomColumnProps } from '@halogenhq/core';

defineProps<CustomColumnProps<{ color: Color }, number>>();
</script>

<template>
    <span :class="colorClass(column.props.color, 'subtle')">{{ value ?? 0 }} in stock</span>
</template>
