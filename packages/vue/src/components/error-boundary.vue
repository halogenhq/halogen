<script setup lang="ts">
import { reportFailure, resetFailedParts } from '@halogenhq/core';
import { onErrorCaptured, shallowRef, watch } from 'vue';

// Keeps what a part throws as it draws in the part's place, where the user may try it again.
const { resetKey, passes } = defineProps<{
    // The part draws again once it changes, as another page of the same component does.
    resetKey?: string;
    // The errors that go on to the boundary around this one.
    passes?: (error: unknown) => boolean;
}>();
defineSlots<{
    default?: () => unknown;
    fallback?: (scope: { retry: () => void; error: unknown }) => unknown;
}>();

const failure = shallowRef<{ error: unknown }>();
const retry = () => {
    resetFailedParts();
    failure.value = undefined;
};

watch(
    () => resetKey,
    () => (failure.value = undefined),
);

// Vue passes on what an event's listener throws too, which leaves the part drawn: 5 and 6 are its codes in a build.
const FROM_LISTENER = /event handler$|#runtime-[56]$/;

onErrorCaptured((error, _, source) => {
    // The server leaves a page that fails to the browser (`ssr.ts`), whose boundaries draw it.
    if (import.meta.env.SSR || FROM_LISTENER.test(source) || passes?.(error)) return;
    reportFailure(error);
    failure.value = { error };
    return false;
});
</script>

<template>
    <slot v-if="failure" name="fallback" :retry="retry" :error="failure.error" />
    <slot v-else />
</template>
