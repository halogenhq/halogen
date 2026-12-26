<script lang="ts">
    import CopyIcon from '@lucide/svelte/icons/copy';
    import { Button } from '@/components/patterns/button';
    import { ItemActions } from '@/components/ui/item';
    import { copyText } from '@/lib/clipboard';
    import { useTranslator } from '@/lib/i18n';

    let { text }: { text: string } = $props();
    const t = useTranslator();
</script>

<ItemActions>
    <Button
        type="button"
        variant="ghost"
        size="icon-sm"
        class="text-muted-foreground"
        aria-label={t('table.copy', { label: text })}
        onclick={() => void copyText(text, t)}
    >
        <CopyIcon aria-hidden="true" />
    </Button>
</ItemActions>
