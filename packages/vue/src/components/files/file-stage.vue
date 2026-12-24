<script setup lang="ts">
import { expiresSoon, isExpired, refreshDelay, type ShownFile } from '@halogenhq/core/files';
import { computed, nextTick, onBeforeUnmount, ref, watch } from 'vue';
import { useFileRefresh } from '@/components/files/file-refresh';
import ZoomedImage from '@/components/files/zoomed-image.vue';
import { useTranslator } from '@/lib/i18n';

// One file, whose URL stays as it is while it shows: a refresh gives another, and a PDF would start over. An expired
// one is asked for first, and one that fails once more.
const { file } = defineProps<{ file: ShownFile }>();
const zoom = defineModel<number>('zoom', { required: true });
const t = useTranslator();
const refresh = useFileRefresh();

const url = ref(refresh.value && expiresSoon(file) ? null : file.url);
const state = ref<'loading' | 'shown' | 'failed'>('loading');
// A frame says nothing of a PDF that it can't load, so one whose link can't be asked for again isn't tried.
const unread = file.viewer === 'pdf' && (navigator.pdfViewerEnabled === false || (!refresh.value && isExpired(file)));

const refreshes = ref(0);
let isAwaited = url.value === null;
let isGone = false;
onBeforeUnmount(() => (isGone = true));

async function ask() {
    await refresh.value?.();
    await nextTick();
    if (isGone) return;
    if (isAwaited) {
        isAwaited = false;
        // The element says nothing more of a URL that it tried.
        if (url.value === file.url) state.value = 'failed';
        url.value = file.url;
    }
    refreshes.value += 1;
}

watch(
    [refresh, () => file.expiresAt, refreshes],
    ([refreshing, expiresAt, count], _, onCleanup) => {
        if (!refreshing) return;
        const delay = refreshDelay(expiresAt, count > 0);
        if (delay === null) return;
        const timer = setTimeout(() => void ask(), delay);
        onCleanup(() => clearTimeout(timer));
    },
    { immediate: true },
);

let isRetried = false;
function onError() {
    if (!refresh.value || isRetried) return void (state.value = 'failed');
    isRetried = true;
    isAwaited = true;
    state.value = 'loading';
    void ask();
}
const onReady = () => (state.value = 'shown');

const problem = computed(() => {
    if (!unread && state.value !== 'failed') return null;
    if (isExpired(file)) return t('files.viewer.expired');
    return t(unread ? 'files.viewer.no_pdf' : 'files.viewer.failed');
});
</script>

<template>
    <div class="@container-size relative flex min-h-0 flex-1 overflow-hidden rounded-md bg-muted">
        <p v-if="problem" role="alert" class="m-auto max-w-sm p-4 text-center text-sm text-muted-foreground">
            {{ problem }}
        </p>
        <template v-else>
            <p
                v-if="state === 'loading'"
                role="status"
                class="absolute inset-0 m-auto h-fit text-center text-sm text-muted-foreground"
            >
                {{ t('files.viewer.loading') }}
            </p>
            <template v-if="url">
                <ZoomedImage
                    v-if="file.viewer === 'image'"
                    :key="url"
                    v-model:zoom="zoom"
                    :name="file.name"
                    :url="url"
                    @ready="onReady"
                    @error="onError"
                />
                <!-- Without `sandbox`, in which no browser draws a PDF. The panel answers the URL with PDFs alone. -->
                <iframe
                    v-else-if="file.viewer === 'pdf'"
                    :src="url"
                    :title="file.name"
                    class="relative size-full"
                    @load="onReady"
                />
                <audio
                    v-else-if="file.viewer === 'audio'"
                    controls
                    :src="url"
                    :aria-label="file.name"
                    class="m-auto w-full max-w-xl px-4"
                    @loadedmetadata="onReady"
                    @error="onError"
                />
                <video
                    v-else-if="file.viewer === 'video'"
                    controls
                    playsinline
                    :src="url"
                    :aria-label="file.name"
                    class="size-full object-contain"
                    @loadedmetadata="onReady"
                    @error="onError"
                />
            </template>
        </template>
    </div>
</template>
