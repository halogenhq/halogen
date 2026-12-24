<script setup lang="ts">
import { describeMissing, hasFailedModule } from '@halogenhq/core/registry';
import { computed, inject } from 'vue';
import FailedNotice from '@/components/failed-notice.vue';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';
import { RETRY_HOST_PART } from '@/lib/registry';

// `isBroken` means that the component's own code failed to load (see `describeMissing`).
const { name, isBroken = false } = defineProps<{ name: string; isBroken?: boolean }>();
const panel = usePanel();
const t = useTranslator();
const retry = inject(RETRY_HOST_PART, undefined);
const modules = computed(() => panel.value.assetModules ?? []);
const retries = () => retry && (isBroken || hasFailedModule(name, modules.value));
</script>

<template>
    <component
        :is="retries() ? FailedNotice : 'div'"
        v-bind="
            retries()
                ? { onRetry: retry }
                : { role: 'alert', class: 'rounded-lg border p-3 text-sm text-muted-foreground' }
        "
    >
        <p>{{ t('forms.unknown_component') }} <code class="font-mono text-foreground">{{ name }}</code></p>
        <p>{{ describeMissing(t, name, modules, isBroken) }}</p>
    </component>
</template>
