<script setup lang="ts">
import { describeMissing } from '@halogenhq/core/registry';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';

// `isBroken` means that the component's own code failed to load (see `describeMissing`).
const { name, isBroken = false } = defineProps<{ name: string; isBroken?: boolean }>();
const panel = usePanel();
const t = useTranslator();
</script>

<template>
    <div role="alert" class="rounded-lg border border-dashed p-3 text-sm text-muted-foreground">
        <p>{{ t('forms.unknown_component') }} <code class="font-mono text-foreground">{{ name }}</code></p>
        <p>{{ describeMissing(t, name, panel.assetModules ?? [], isBroken) }}</p>
    </div>
</template>
