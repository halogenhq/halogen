<script setup lang="ts">
import type { SaveButton } from '@halogenhq/core';
import { Button, type ButtonSize } from '@/components/patterns/button';

defineProps<{
    buttons: SaveButton[];
    size?: ButtonSize;
    // The button whose save runs.
    sent?: string;
    disabled: boolean;
}>();
const emit = defineEmits<{ press: [button: SaveButton, element: HTMLElement] }>();
</script>

<!-- None submits the form, so that Enter stays with the form's own save. -->
<template>
    <Button
        v-for="button in buttons"
        :key="button.name"
        type="button"
        variant="outline"
        :size="size"
        :pending="sent === button.name"
        :disabled="disabled"
        @click="(event: MouseEvent) => emit('press', button, event.currentTarget as HTMLElement)"
    >
        {{ button.label }}
    </Button>
</template>
