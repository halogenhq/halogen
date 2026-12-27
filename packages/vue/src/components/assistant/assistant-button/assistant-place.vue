<script lang="ts">
import { lazyPart } from '@/lib/lazy';
import { load } from './owners';

const Assistant = lazyPart(load);
</script>

<script setup lang="ts">
import { onMounted, onUnmounted, watch } from 'vue';
import { usePageOffer } from '@/components/assistant/page-offer';
import { useSidePanel } from '@/components/patterns/side-panel';
import PartSuspense from '@/components/suspense.vue';
import { useTranslator } from '@/lib/i18n';
import { useKeyBindings } from '@/lib/use-key-bindings';
import { owners, reachAssistant, type Owner } from './owners';

const { keys, description } = defineProps<{ keys: string; description?: string }>();

const t = useTranslator();
const { isOpen, open, close, hasFocus, target, tools } = useSidePanel('assistant', () => ({
    title: t('assistant.title'),
    description,
}));
// The assistant's code may still be on its way as the shortcut asks for the composer, which then takes the focus as it
// shows, unless the panel closes first.
let focusComposer: (() => void) | null = null;
let focusOnShow = false;
function composerShows(focus: (() => void) | null) {
    focusComposer = focus;
    if (!focus || !focusOnShow) return;
    focusOnShow = false;
    focus();
}
watch(isOpen, (opened) => {
    if (!opened) focusOnShow = false;
});

const owner: Owner = {
    toggle: () => (isOpen.value ? close() : open()),
    reach: () => {
        if (!isOpen.value) open();
        else if (hasFocus()) close();
        else if (focusComposer) focusComposer();
        else focusOnShow = true;
    },
    ask: () => {
        focusOnShow = !isOpen.value;
        if (isOpen.value) focusComposer?.();
        else open();
    },
};
onMounted(() => owners.add(owner));
onUnmounted(() => owners.delete(owner));

useKeyBindings(() => [
    { id: 'halogen:assistant', label: t('assistant.open'), keys, isPanel: true, run: reachAssistant },
]);
usePageOffer();
</script>

<template>
    <Teleport v-if="target" :to="target">
        <PartSuspense><Assistant :tools="tools" @composer="composerShows" /></PartSuspense>
    </Teleport>
</template>
