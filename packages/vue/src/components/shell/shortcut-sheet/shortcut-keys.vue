<script setup lang="ts">
import { useShortcutHint } from '@ui-sdk/vue/shortcuts';
import { Kbd } from '@/components/ui/kbd';

// As UI SDK writes the keys for the platform, `⇧⌘P` on a Mac and `Ctrl+Shift+P` elsewhere, with the names that
// `aria-keyshortcuts` gives them for a screen reader.
const { binding } = defineProps<{ binding: string }>();
const { text, ariaKeyshortcuts } = useShortcutHint(() => binding);
</script>

<template>
    <Kbd aria-hidden="true">{{ text }}</Kbd>
    <span class="sr-only">{{ ariaKeyshortcuts }}</span>
</template>
