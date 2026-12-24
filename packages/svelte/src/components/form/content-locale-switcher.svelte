<script module lang="ts">
    export type Mark = 'errors' | 'missing' | 'none';
</script>

<script lang="ts">
    import type { ContentLocale } from '@halogenhq/core';
    import CircleAlertIcon from '@lucide/svelte/icons/circle-alert';
    import { Segment, Segmented } from '@/components/patterns/segmented';
    import { NameTip } from '@/components/patterns/tip';
    import { useTranslator } from '@/lib/i18n';

    // The content locale that a list's or an infolist's translatable values show, which the server reads them in.
    let {
        locales,
        value,
        marks = [],
        onChange,
    }: {
        locales: readonly ContentLocale[];
        value: string;
        marks?: readonly Mark[];
        onChange: (locale: string) => void;
    } = $props();
    const t = useTranslator();

    function nameOf(label: string, mark: Mark | undefined) {
        if (mark === 'errors') return t('forms.locales.has_errors', { locale: label });
        if (mark === 'missing') return t('forms.locales.missing', { locale: label });
        return label;
    }
</script>

<div data-halogen-locale-switcher="" class="flex items-center gap-2">
    <span class="text-sm text-muted-foreground">{t('forms.locales.label')}</span>
    <Segmented aria-label={t('forms.locales.label')} size="sm" bind:value={() => value, onChange}>
        {#each locales as { code, label }, index (code)}
            <NameTip name={nameOf(label, marks[index])}>
                {#snippet render({ props })}
                    <Segment {...props} value={code} class="h-7 text-muted-foreground aria-pressed:text-foreground">
                        {label}
                        {#if marks[index] === 'errors'}
                            <CircleAlertIcon aria-hidden="true" class="text-destructive" />
                        {:else if marks[index] === 'missing'}
                            <span aria-hidden="true" class="size-1.5 rounded-full bg-muted-foreground"></span>
                        {/if}
                    </Segment>
                {/snippet}
            </NameTip>
        {/each}
    </Segmented>
</div>
