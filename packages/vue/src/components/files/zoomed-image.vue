<script setup lang="ts">
import { computed, shallowRef, useTemplateRef, watch } from 'vue';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

// It fits the window at a zoom of 1, and past it scrolls about its middle, which the arrows, a finger and a wheel do.
defineProps<{ name: string; url: string }>();
const zoom = defineModel<number>('zoom', { required: true });
const emit = defineEmits<{ ready: []; error: [] }>();
const t = useTranslator();
const scroller = useTemplateRef('scroller');
const size = shallowRef<{ width: number; height: number }>();

watch(
    zoom,
    (next, last) => {
        const box = scroller.value;
        if (!box) return;
        const ratio = next / last;
        box.scrollLeft = (box.scrollLeft + box.clientWidth / 2) * ratio - box.clientWidth / 2;
        box.scrollTop = (box.scrollTop + box.clientHeight / 2) * ratio - box.clientHeight / 2;
    },
    { flush: 'post' },
);

const style = computed(() => {
    if (!size.value) return undefined;
    const { width, height } = size.value;
    const scale = width / height;
    return { width: `calc(${zoom.value} * min(${width}px, 100cqw, 100cqh * ${scale}))`, aspectRatio: String(scale) };
});

function onLoad(event: Event) {
    const { naturalWidth, naturalHeight } = event.currentTarget as HTMLImageElement;
    if (naturalWidth && naturalHeight) size.value = { width: naturalWidth, height: naturalHeight };
    emit('ready');
}
</script>

<template>
    <!-- Left to right, as an image is, so that its scroll counts from the left. The buttons zoom for whoever can't click
    twice, and the focus is what lets the arrows scroll. -->
    <div
        ref="scroller"
        dir="ltr"
        role="group"
        :aria-label="t('files.viewer.image', { zoom: zoom * 100 })"
        :tabindex="zoom > 1 ? 0 : -1"
        class="flex size-full overflow-auto rounded-md outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset"
        @dblclick="zoom = zoom === 1 ? 2 : 1"
    >
        <img
            :src="url"
            :alt="name"
            :class="cn('m-auto max-w-none shrink-0', !size && 'opacity-0')"
            :style="style"
            @load="onLoad"
            @error="emit('error')"
        />
    </div>
</template>
