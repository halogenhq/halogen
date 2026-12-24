<script setup lang="ts">
import { SelectValue } from '@/components/ui/select';
import type { Choice } from './choice';

defineProps<{ choice: Choice }>();
</script>

<template>
    <SelectValue v-slot="{ state }" class="min-w-0">
        <!-- The server that renders the page may name a code otherwise than the browser. -->
        <span class="truncate" :data-allow-mismatch="choice.codes ? 'text' : undefined">{{
            state.placeholder ? choice.placeholder : state.label
        }}</span>
    </SelectValue>
</template>
