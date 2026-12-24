<script module lang="ts">
    import { isBlankText } from '@halogenhq/core';

    export function isBlank(value: unknown) {
        return (
            value === null ||
            value === undefined ||
            (typeof value === 'string' && isBlankText(value)) ||
            (Array.isArray(value) && value.length === 0)
        );
    }
</script>

<script lang="ts">
    import { useTranslator } from '@/lib/i18n';

    let { text }: { text?: string | null } = $props();
    const t = useTranslator();
</script>

<span class="text-muted-foreground">
    {#if text}{text}{:else}<span aria-hidden="true">—</span><span class="sr-only">{t('values.empty')}</span>{/if}
</span>
