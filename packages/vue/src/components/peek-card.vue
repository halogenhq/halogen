<script lang="ts">
import type { RecordPeek } from '@halogenhq/core';
import { router } from '@inertiajs/vue3';
import { getJson } from '@/lib/http';

// What each URL answered since the page's last response, so that a card that opens again asks nothing.
const answers = new Map<string, Promise<RecordPeek>>();

router.on('success', () => answers.clear());

function read(url: string) {
    let answer = answers.get(url);
    if (!answer) {
        answer = getJson<RecordPeek>(url);
        answers.set(url, answer);
        answer.catch(() => answers.delete(url));
    }
    return answer;
}
</script>

<script setup lang="ts">
import { shallowRef, watchPostEffect } from 'vue';
import FileProps from '@/components/files/file-props.vue';
import InfolistRenderer from '@/components/infolist-renderer.vue';
import { useTranslator } from '@/lib/i18n';
import PeekLoading from './peek-loading.vue';

const { url } = defineProps<{ url: string }>();
const t = useTranslator();
const shown = shallowRef<{ url: string; peek?: RecordPeek }>();

watchPostEffect((onCleanup) => {
    const asked = url;
    let left = false;
    onCleanup(() => (left = true));
    read(asked).then(
        (peek) => {
            if (!left) shown.value = { url: asked, peek };
        },
        () => {
            if (!left) shown.value = { url: asked };
        },
    );
});
</script>

<template>
    <PeekLoading v-if="shown?.url !== url" />
    <p v-else-if="!shown.peek" role="alert" class="text-sm text-muted-foreground">{{ t('peek.failed') }}</p>
    <FileProps v-else :value="null">
        <InfolistRenderer
            :infolist="shown.peek.infolist"
            :record="shown.peek.states.values"
            :entry-urls="shown.peek.states.urls"
        />
    </FileProps>
</template>
