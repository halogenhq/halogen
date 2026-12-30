<script module lang="ts">
    import type { TextFormat } from '@halogenhq/core/value-look';
    import { lazyPart } from '@/lib/lazy';

    const PhoneNumber = lazyPart(() => import('@/components/phone-number.svelte'), 'PhoneNumber');
</script>

<script lang="ts">
    import { formatNumber } from '@halogenhq/core';
    import { codeName } from '@halogenhq/core/codes';
    import { formatDate } from '@halogenhq/core/formatted-date';
    import { forValue, valueText } from '@halogenhq/core/table';
    import Suspense from '@/components/suspense.svelte';
    import { useFormattingLocale, useTimeZone } from '@/lib/format';
    import { useLanguage, useTranslator } from '@/lib/i18n';
    import Cut from './cut.svelte';
    import { useRecords } from './text';

    // A value in its column's or its entry's format, without its color, its prefix and its suffix.
    let { format, item }: { format: TextFormat; item: unknown } = $props();
    const t = useTranslator();
    const timeZone = useTimeZone();
    const locale = useFormattingLocale();
    const language = useLanguage();
    const records = useRecords();

    const label = $derived(forValue(format.labels, item)?.label);

    const written = $derived.by(() => {
        if (typeof item === 'boolean') return t(item ? 'values.true' : 'values.false');
        return (format.numeric && formatNumber(item, { locale: locale.current, ...format.numeric })) || undefined;
    });

    const date = $derived.by(() => {
        if (!format.format || typeof item !== 'string') return null;
        if (format.format === 'since') records();
        return formatDate(item, {
            format: format.format,
            locale: locale.current,
            timeZone: format.timezone ?? timeZone.current,
            dateStyle: format.dateStyle ?? undefined,
            timeStyle: format.timeStyle ?? undefined,
        });
    });
    const cuts = $derived({ words: format.words, limit: format.limit });
</script>

{#if label !== undefined}
    <Cut text={label} {...cuts} />
{:else if format.nameOf && typeof item === 'string'}
    <span><Cut text={codeName(format.nameOf, item, language.current, format.codes)} {...cuts} /></span>
{:else if format.phone && typeof item === 'string'}
    <Suspense>
        <PhoneNumber value={item} format={format.phone} linked={!!format.linked} />
        {#snippet fallback()}{item}{/snippet}
    </Suspense>
{:else if written !== undefined}
    {written}
{:else if date}
    <time datetime={date.machine} title={format.format === 'dateTime' ? undefined : date.full}>{date.text}</time>
{:else}
    <Cut text={valueText(item)} {...cuts} />
{/if}
