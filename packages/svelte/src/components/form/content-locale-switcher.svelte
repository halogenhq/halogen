<script module lang="ts">
    export type Mark = 'errors' | 'missing' | 'none';
</script>

<script lang="ts">
    import type { ContentLocale } from '@halogenhq/core';
    import CircleAlertIcon from '@lucide/svelte/icons/circle-alert';
    import type { Snippet } from 'svelte';
    import { RequiredMark } from '@/components/fields/field-label';
    import { Segment, Segmented } from '@/components/patterns/segmented';
    import { NameTip } from '@/components/patterns/tip';
    import { useTranslator } from '@/lib/i18n';

    // The content locale that a list's or an infolist's translatable values show, which the server reads them in.
    let {
        locales,
        value,
        marks = [],
        required = [],
        onChange,
        children,
    }: {
        locales: readonly ContentLocale[];
        value: string;
        marks?: readonly Mark[];
        // The codes of those that a field needs a value in.
        required?: readonly string[];
        onChange: (locale: string) => void;
        // What follows the locales.
        children?: Snippet;
    } = $props();
    const t = useTranslator();

    function nameOf({ code, label }: ContentLocale, mark: Mark | undefined) {
        const locale = required.includes(code) ? t('forms.locales.required', { locale: label }) : label;
        if (mark === 'errors') return t('forms.locales.has_errors', { locale });
        if (mark === 'missing') return t('forms.locales.missing', { locale });
        return locale;
    }
</script>

<div data-halogen-locale-switcher="" class="flex flex-wrap items-center gap-2">
    <span class="text-sm text-muted-foreground">{t('forms.locales.label')}</span>
    <Segmented aria-label={t('forms.locales.label')} size="sm" bind:value={() => value, onChange}>
        {#each locales as locale, index (locale.code)}
            <NameTip name={nameOf(locale, marks[index])}>
                {#snippet render({ props })}
                    <Segment
                        {...props}
                        value={locale.code}
                        class="h-7 text-muted-foreground aria-pressed:text-foreground"
                    >
                        {locale.label}
                        {#if required.includes(locale.code)}<RequiredMark />{/if}
                        {#if marks[index] === 'errors'}
                            <CircleAlertIcon aria-hidden="true" class="text-destructive" />
                        {:else if marks[index] === 'missing'}
                            <span
                                aria-hidden="true"
                                class="size-1.5 rounded-full bg-muted-foreground forced-colors:bg-[CanvasText]"
                            ></span>
                        {/if}
                    </Segment>
                {/snippet}
            </NameTip>
        {/each}
    </Segmented>
    {@render children?.()}
</div>
