<script setup lang="ts">
import { FieldLabel } from '@/components/ui/field';
import { InputGroupAddon } from '@/components/ui/input-group';

// The label at the start of an input group, tied to its input.
defineProps<{ label: string; id: string }>();
</script>

<template>
    <InputGroupAddon align="inline-start">
        <FieldLabel :for="id" class="text-foreground" :data-field-control="id">{{ label }}</FieldLabel>
    </InputGroupAddon>
</template>
