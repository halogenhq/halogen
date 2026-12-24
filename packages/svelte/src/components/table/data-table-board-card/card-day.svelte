<script lang="ts">
    import { formatDate, formatDay } from '@halogenhq/core/formatted-date';
    import type { PlainColumn } from '@halogenhq/core/table';
    import { Tip } from '@/components/patterns/tip';
    import { CardCell } from '@/components/table/data-table-cards';
    import { useFormattingLocale, useTimeZone } from '@/lib/format';

    let { column, value, labelled }: { column: PlainColumn; value: string; labelled: boolean } = $props();
    const locale = useFormattingLocale();
    const panelZone = useTimeZone();
    const zone = $derived({ locale: locale.current, timeZone: column.timezone ?? panelZone.current });
    const day = $derived(formatDay(value, zone));
    const full = $derived.by(() => {
        const own = day?.full ?? '';
        const more = column.dateTooltip && formatDate(value, { ...zone, format: column.dateTooltip })?.text;
        const said = more && more !== own ? `${own} · ${more}` : own;
        return labelled ? said : `${column.label}: ${said}`;
    });
</script>

{#if !day}
    <CardCell {column} record={{ [column.name]: value }} truncate />
{:else}
    <Tip type="label" text={full}>
        {#snippet render({ props })}
            <!-- A finger opens no tooltip, so a screen reader reads the whole date. -->
            <span class="cursor-default" {...props}>
                <time datetime={day.machine}>
                    <span aria-hidden="true">{day.text}</span><span class="sr-only">{day.full}</span>
                </time>
            </span>
        {/snippet}
    </Tip>
{/if}
