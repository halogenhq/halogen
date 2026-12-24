<script setup lang="ts">
import { LAZY } from '@halogenhq/core/table';
import { WhenVisible } from '@inertiajs/vue3';

const { keys } = defineProps<{ keys: string[] }>();
const emit = defineEmits<{ loaded: [keys: string[]] }>();
const loaded = () => emit('loaded', keys);
</script>

<template>
    <div aria-hidden="true" class="pointer-events-none absolute inset-0 *:h-full">
        <WhenVisible
            data="lazyStates"
            :params="{ data: { [LAZY]: keys }, preserveUrl: true, onSuccess: loaded }"
            always
        >
            <template #fallback />
        </WhenVisible>
    </div>
</template>
