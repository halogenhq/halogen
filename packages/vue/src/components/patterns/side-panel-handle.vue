<script lang="ts">
import { sidePanelHandle } from '@halogenhq/core/side-panel';
import { createParts } from '@ui-sdk/vue/primitive';

const { Root: Handle } = createParts(sidePanelHandle, { root: 'div' });
</script>

<script setup lang="ts">
import { useTranslator } from '@/lib/i18n';

// The edge between the page and the side panel, which the pointer drags and the arrow keys move. A chunk of its own,
// which only an open panel loads.
const { width, panel } = defineProps<{
    width: number;
    // The panel's element ID, which the handle sizes.
    panel: string;
}>();
const emit = defineEmits<{ 'update:width': [width: number]; widthCommit: [width: number] }>();
const t = useTranslator();
</script>

<template>
    <Handle
        :width="width"
        :aria-label="t('layout.resize_side_panel')"
        :aria-controls="panel"
        class="absolute inset-y-0 -start-1 z-10 w-2 cursor-col-resize touch-none outline-none after:absolute after:inset-y-0 after:start-1 after:w-px after:bg-transparent hover:after:bg-ring focus-visible:after:bg-ring"
        @width-change="(next: number) => emit('update:width', next)"
        @width-commit="(next: number) => emit('widthCommit', next)"
    />
</template>
