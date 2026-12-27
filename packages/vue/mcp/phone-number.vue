<script setup lang="ts">
// Takes the place of the panel's in the card, which shows a number as it is stored rather than bring the numbering plan
// of every country.
const { value } = defineProps<{ value: string }>();
defineOptions({ inheritAttrs: false });
</script>

<template>
    <bdi dir="ltr">{{ value }}</bdi>
</template>
