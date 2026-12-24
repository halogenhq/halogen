<script setup lang="ts">
// What follows the record waits for the code that draws it, which would push it down the page as it lands.
const props = defineProps<{ code: Promise<unknown> }>();
await props.code;
</script>

<template><slot /></template>
