<script setup lang="ts">
import { Button } from '@/components/patterns/button';

// While `pending` it is disabled but keeps focus, as UI SDK's Button asks of a form whose submit handler is async.
const { pending = false } = defineProps<{ pending?: boolean }>();
</script>

<template>
    <Button type="submit" :pending="pending"><slot /></Button>
</template>
