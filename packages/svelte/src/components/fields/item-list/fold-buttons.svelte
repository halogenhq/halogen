<script lang="ts">
    import type { Fold } from '@halogenhq/core/list-fields';
    import { Button } from '@/components/patterns/button';
    import { useTranslator } from '@/lib/i18n';

    let { onFold }: { onFold: (fold: Fold) => void } = $props();
    const t = useTranslator();
</script>

<div class="flex flex-wrap justify-end gap-1">
    <Button type="button" variant="ghost" size="sm" onclick={() => onFold({ open: false })}>
        {t('forms.fields.repeater.collapse_all')}
    </Button>
    <Button type="button" variant="ghost" size="sm" onclick={() => onFold({ open: true })}>
        {t('forms.fields.repeater.expand_all')}
    </Button>
</div>
