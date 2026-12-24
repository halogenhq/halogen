<script lang="ts">
import { lazyPart } from '@/lib/lazy';

const DiscussionSheet = lazyPart(() => import('./discussion-sheet.vue'));
</script>

<script setup lang="ts">
import type { Discussion } from '@halogenhq/core';
import { fetchThread, lastSeenKey, readLastSeen } from '@halogenhq/core/discussions';
import { usePage } from '@inertiajs/vue3';
import { MessageCircleIcon } from '@lucide/vue';
import { computed, ref, watchPostEffect } from 'vue';
import { Button } from '@/components/patterns/button';
import { useSidePanel } from '@/components/patterns/side-panel';
import StatusBadge from '@/components/patterns/status-badge.vue';
import PartSuspense from '@/components/suspense.vue';
import { useTranslator } from '@/lib/i18n';

// The count starts after the newest message that the user saw in this browser, and the server counts it only once the
// discussion's newest message is one the user hasn't seen. Below `sm` the button keeps its icon and its count alone, so
// that the page's own actions keep their room on a phone.
const { discussion } = defineProps<{ discussion: Discussion }>();

const t = useTranslator();
const page = usePage();
const seenKey = computed(() => lastSeenKey(page.props, discussion.url));
const { isOpen, open, target } = useSidePanel('discussion', () => ({ title: t('discussions.title'), isSheet: true }));
const unread = ref(0);

watchPostEffect((onCleanup) => {
    const { url, latest } = discussion;
    const seen = isOpen.value ? null : readLastSeen(seenKey.value);
    if (isOpen.value || !latest || latest === seen) {
        unread.value = 0;
        return;
    }
    const controller = new AbortController();
    fetchThread(url, { seen }, controller.signal).then(
        (thread) => (unread.value = thread.unread),
        () => {},
    );
    onCleanup(() => controller.abort());
});
</script>

<template>
    <!-- As the header's other actions. A phone's icon alone is as wide. -->
    <Button
        variant="outline"
        size="lg"
        class="max-sm:min-w-9"
        :aria-expanded="isOpen"
        :aria-label="unread > 0 ? t('discussions.button_unread', { count: unread }) : undefined"
        @click="open"
    >
        <MessageCircleIcon aria-hidden="true" /><span class="max-sm:sr-only">{{ t('discussions.button') }}</span
        ><StatusBadge v-if="unread > 0" aria-hidden="true">{{ unread }}</StatusBadge>
    </Button>
    <Teleport v-if="target" :to="target">
        <PartSuspense><DiscussionSheet :discussion="discussion" :seen-key="seenKey" /></PartSuspense>
    </Teleport>
</template>
