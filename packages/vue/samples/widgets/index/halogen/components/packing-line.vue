<script setup lang="ts">
import type { CustomWidgetProps } from '@halogenhq/core';

type PackingLineData = { pending: number; processing: number };

defineProps<CustomWidgetProps<PackingLineData>>();
</script>

<template>
    <p>{{ props.pending }} waiting, {{ props.processing }} on the packing table</p>
</template>
