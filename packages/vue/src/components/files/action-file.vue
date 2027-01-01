<script setup lang="ts">
import { followFiles } from '@halogenhq/core';
import type { ShownFile } from '@halogenhq/core/files';
import { onBeforeUnmount, onMounted, shallowRef } from 'vue';
import { useFileViewer } from '@/components/files/use-file-viewer';

// The layout's viewer of the file that an action's run answers with, which outlives the modal that ran it.
const files = shallowRef<ShownFile[]>([]);
const { opener, viewer: Viewer } = useFileViewer(files);
let stop: (() => void) | undefined;
onMounted(() => {
    stop = followFiles((file) => {
        files.value = [file];
        opener(0).onClick();
    });
});
onBeforeUnmount(() => stop?.());
</script>

<template>
    <Viewer />
</template>
