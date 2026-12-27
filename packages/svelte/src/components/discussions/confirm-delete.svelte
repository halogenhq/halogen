<script lang="ts">
    import { Button } from '@/components/patterns/button';
    import { useTranslator } from '@/lib/i18n';

    // Asks in the place of a message's actions.
    let { onDelete, onCancel }: { onDelete?: () => void; onCancel: () => void } = $props();
    const t = useTranslator();
</script>

<span class="self-center text-xs text-muted-foreground">{t('discussions.delete_confirm')}</span>
<Button variant="destructive" size="xs" onclick={onDelete}>{t('discussions.delete')}</Button>
<Button variant="ghost" size="xs" onclick={onCancel}>{t('discussions.composer.cancel')}</Button>
