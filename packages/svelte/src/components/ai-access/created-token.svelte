<script lang="ts">
    import type { CreatedAccessToken } from '@halogenhq/core';
    import CopyOnce from '@/components/copy-once.svelte';
    import { useTranslator } from '@/lib/i18n';

    // Shown once, with the panel's MCP URL that a client connects to, which a panel that serves its HTTP API alone has
    // none of.
    let { created, onDone }: { created: CreatedAccessToken; onDone: () => void } = $props();
    const t = useTranslator();
    const values = $derived([
        { label: t('ai.tokens.token'), value: created.plainText },
        ...(created.mcpUrl === undefined ? [] : [{ label: t('ai.mcp_url'), value: created.mcpUrl }]),
    ]);
</script>

<CopyOnce title={t('ai.tokens.created')} description={t('ai.tokens.copy_once')} {values} {onDone} />
