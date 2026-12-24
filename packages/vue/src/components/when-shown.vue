<script setup lang="ts">
import { isWriting, yieldToWrites } from '@halogenhq/core';
import { router, usePage } from '@inertiajs/vue3';
import { computed, ref, useTemplateRef, watchPostEffect } from 'vue';
import { useIsWriting } from '@/lib/writes';

// Shows its content once the page has `prop`, or once its load failed and the page rescued it, and the `fallback` slot
// until then. Inertia's `<WhenVisible>` asks even during a write, whose page replaces what it loads, and asks again for
// a prop that the page rescued for as long as it shows; this asks once, after the write.
const { prop, eager = false, wait = false } = defineProps<{ prop: string; eager?: boolean; wait?: boolean }>();
defineSlots<{ default?: () => unknown; fallback?: () => unknown }>();

const page = usePage();
// The server leaves `rescuedProps` out when it rescued none.
const loaded = computed(() => page.props[prop] !== undefined || !!page.rescuedProps?.includes(prop));
const writing = useIsWriting();
const place = useTemplateRef('place');
const shown = ref(false);
let fetching = false;

watchPostEffect((onCleanup) => {
    if (loaded.value || eager || !place.value) return;
    // A busy page can report several changes at once, oldest first, as its layout moves before the observer runs.
    const observer = new IntersectionObserver((entries) => (shown.value = entries.at(-1)!.isIntersecting));
    observer.observe(place.value);
    onCleanup(() => observer.disconnect());
});

watchPostEffect(() => {
    if (loaded.value || wait || !(shown.value || eager) || writing.value || isWriting() || fetching) return;
    fetching = true;
    router.reload(yieldToWrites({ only: [prop], preserveErrors: true, onFinish: () => (fetching = false) }));
});
</script>

<template>
    <slot v-if="loaded" />
    <div v-else ref="place"><slot name="fallback" /></div>
</template>
