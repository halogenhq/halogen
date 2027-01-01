<script setup lang="ts">
import type { CreatedAccessToken } from '@halogenhq/core';
import { computed } from 'vue';
import CopyOnce from '@/components/copy-once.vue';
import { useTranslator } from '@/lib/i18n';

// Shown once, with the panel's MCP URL that a client connects to, which a panel that serves its HTTP API alone has none of.
const { created } = defineProps<{ created: CreatedAccessToken }>();
const emit = defineEmits<{ done: [] }>();
const t = useTranslator();
const values = computed(() => [
    { label: t('ai.tokens.token'), value: created.plainText },
    ...(created.mcpUrl === undefined ? [] : [{ label: t('ai.mcp_url'), value: created.mcpUrl }]),
]);
</script>

<template>
    <CopyOnce
        :title="t('ai.tokens.created')"
        :description="t('ai.tokens.copy_once')"
        :values="values"
        @done="emit('done')"
    />
</template>
