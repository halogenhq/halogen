<script setup lang="ts">
import { WhenVisible } from '@inertiajs/vue3';
import { computed, inject } from 'vue';
import FileProps from '@/components/files/file-props.vue';
import { FILE_PROPS } from '@/components/files/file-refresh';
import { useIsWriting } from '@/lib/writes';
import type { InfolistContext } from './context';
import EntriesSkeleton from './entries-skeleton.vue';

// The page that a write in flight lands on would replace the entries' states that load before it, so they load after.
const { section, heading, context } = defineProps<{
    section: string;
    heading: string;
    context: InfolistContext;
}>();
defineSlots<{ default?: (scope: { loaded: InfolistContext }) => unknown }>();

const writing = useIsWriting();
const loaded = computed((): InfolistContext | undefined => {
    const states = context.lazyEntries[section];
    if (!states) return undefined;
    return {
        ...context,
        values: { ...context.values, ...states.values },
        urls: { ...context.urls, ...states.urls },
    };
});
const prop = computed(() => `lazyEntries.${section}`);

// The section's own prop holds its files.
const around = inject(FILE_PROPS, null);
const files = computed(() => (around?.value ? [prop.value] : null));
</script>

<template>
    <FileProps v-if="loaded" :value="files"><slot :loaded="loaded" /></FileProps>
    <EntriesSkeleton v-else-if="writing" :label="heading" />
    <WhenVisible v-else :data="prop">
        <EntriesSkeleton :label="heading" />
        <template #fallback><EntriesSkeleton :label="heading" /></template>
    </WhenVisible>
</template>
