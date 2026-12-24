<script lang="ts">
    import { NameTip } from '@/components/patterns/tip';
    import { useTranslator } from '@/lib/i18n';

    // The locale that a translatable value came from where the shown content locale has none, beside the value.
    let { locale }: { locale: string } = $props();
    const t = useTranslator();
</script>

<NameTip
    name={t('forms.locales.fallback', { locale })}
    class="inline-flex shrink-0 rounded-sm border px-1 text-xs text-muted-foreground uppercase"
>
    {#snippet render({ props })}<span role="img" data-halogen-fallback-locale="" {...props}>{locale}</span>{/snippet}
</NameTip>
