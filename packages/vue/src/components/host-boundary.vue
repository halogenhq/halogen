<script setup lang="ts">
import { retryHostPart } from '@halogenhq/core/registry';
import { provide, ref } from 'vue';
import ErrorBoundary from '@/components/error-boundary.vue';
import FailedNotice from '@/components/failed-notice.vue';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';
import { forgetFailedComponent, RETRY_HOST_PART } from '@/lib/registry';

// What a host's component throws stays in its place, with a way to try it again.
const { name } = defineProps<{ name: string }>();
const t = useTranslator();
const panel = usePanel();
const tries = ref(0);

// Loads again what failed of the component's code.
provide(RETRY_HOST_PART, () => {
    forgetFailedComponent(name);
    void retryHostPart(name, panel.value.assetModules ?? []).then(() => tries.value++);
});
</script>

<template>
    <ErrorBoundary :key="tries" :reset-key="name">
        <template #fallback="{ retry }">
            <FailedNotice @retry="retry">
                <p>{{ t('errors.component_threw') }} <code class="font-mono text-foreground">{{ name }}</code></p>
                <p>{{ t('errors.descriptions.component_threw') }}</p>
            </FailedNotice>
        </template>
        <slot />
    </ErrorBoundary>
</template>
