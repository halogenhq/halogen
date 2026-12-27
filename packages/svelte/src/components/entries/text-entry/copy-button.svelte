<script lang="ts">
    import { isBlank, valueText } from '@halogenhq/core/table';
    import CopyIcon from '@lucide/svelte/icons/copy';
    import { Button } from '@/components/patterns/button';
    import { copyText } from '@/lib/clipboard';
    import { useTranslator } from '@/lib/i18n';

    // A button that copies the entry's value, the items of a list separated by commas, to the clipboard.
    let { label, value }: { label: string; value: unknown } = $props();
    const t = useTranslator();
    const items = $derived((Array.isArray(value) ? value : [value]).filter((item) => !isBlank(item)));

    const textOf = (item: unknown) => (typeof item === 'object' ? JSON.stringify(item, null, 2) : valueText(item));
</script>

{#if items.length > 0}
    <Button
        variant="ghost"
        size="icon-xs"
        class="-my-0.5"
        aria-label={t('table.copy', { label })}
        onclick={() => copyText(items.map(textOf).join(', '), t)}
    >
        <CopyIcon />
    </Button>
{/if}
