<script setup lang="ts">
import type { FileDetails } from '@halogenhq/core';
import { expiresSoon } from '@halogenhq/core/files';
import { nextTick } from 'vue';
import { useFileRefresh } from '@/components/files/file-refresh';

// Downloads `file`, after a refresh of the page's files when its link has expired.
const { file } = defineProps<{ file: FileDetails }>();
const refresh = useFileRefresh();
// The click that follows a refresh goes through, whatever the browser's clock says of the link.
let passes = false;

async function follow(event: MouseEvent) {
    if (passes || !refresh.value || !expiresSoon(file)) return;
    event.preventDefault();
    const link = event.currentTarget as HTMLAnchorElement;
    await refresh.value();
    await nextTick();
    passes = true;
    link.click();
    passes = false;
}
</script>

<template>
    <a :href="file.downloadUrl" :download="file.name" @click="follow"><slot /></a>
</template>
