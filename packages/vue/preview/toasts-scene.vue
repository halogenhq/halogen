<script lang="ts">
// `bottom-4` and `top-4` in the toaster's region.
const TOAST_INSET = 16;
</script>

<script setup lang="ts">
import type { NotificationScene } from '@halogenhq/conformance/scene';
import { onBeforeUnmount, onMounted, ref, useTemplateRef } from 'vue';
import Loading from '@/components/loading.vue';
import Toaster, { toaster } from '@/components/toaster.vue';
import { toast } from '@/lib/toast';

// Over a box as tall as the toasts' stack, since the toaster's region is fixed to the window, which is the frame, as
// tall as what it draws. The scene counts as loading until every toast is there, which waits for the code of its icon
// and actions. The box takes a toast's height from its content, which keeps its size while the toast's box grows as it
// enters.
const { toasts } = defineProps<{ toasts: NotificationScene['toasts'] }>();
const box = useTemplateRef('box');
const height = ref(0);
const isAdded = ref(false);

const resizes = new ResizeObserver(() => {
    const shown = [...(box.value?.querySelectorAll<HTMLElement>('[data-slot="toast-content"]') ?? [])];
    const tallest = Math.max(0, ...shown.map((content) => content.scrollHeight));
    height.value = tallest && tallest + (shown.length - 1) * 12 + 2 * TOAST_INSET;
});
const parts = new MutationObserver(() => {
    for (const part of box.value!.querySelectorAll('[data-slot="toast-content"] > *')) resizes.observe(part);
});
onMounted(async () => {
    parts.observe(box.value!, { childList: true, subtree: true });
    await Promise.all(toasts.map((notification) => toast({ ...notification, duration: 'persistent' })));
    isAdded.value = true;
});
onBeforeUnmount(() => {
    parts.disconnect();
    resizes.disconnect();
    toaster.dismiss();
});
</script>

<template>
    <div ref="box" :style="{ height: `${height}px` }">
        <Toaster />
        <Loading v-if="!isAdded" />
    </div>
</template>
