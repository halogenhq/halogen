<script lang="ts">
    import { colorClass, splitList, type TextEntry } from '@halogenhq/core';
    import { formatDate } from '@halogenhq/core/formatted-date';
    import { forValue, isBlank } from '@halogenhq/core/table';
    import Icon from '@/components/icon.svelte';
    import { Button } from '@/components/patterns/button';
    import { SharedTips } from '@/components/patterns/tip';
    import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
    import { cn } from '@/lib/cn';
    import { useFormattingLocale, useTimeZone } from '@/lib/format';
    import { useTranslator } from '@/lib/i18n';
    import TextValues from './text-values.svelte';

    // Formats a value as a text column does (`TextColumnCell`), in the page's foreground. A timestamp without a
    // `format` shows as a date and a time.
    let { component, value, linked = false }: { component: TextEntry; value: unknown; linked?: boolean } = $props();
    const t = useTranslator();
    const timeZone = useTimeZone();
    const locale = useFormattingLocale();
    let expanded = $state(false);

    const items = $derived.by(() => {
        const separated = typeof value === 'string' && component.separator;
        const all = separated ? splitList(value as string, separated) : Array.isArray(value) ? value : [value];
        return all.filter((item) => !isBlank(item));
    });
    const limited = $derived(component.limitList && !expanded ? items.slice(0, component.limitList) : items);
    const hidden = $derived(component.limitList ? items.length - component.limitList : 0);
    const more = $derived(
        hidden > 0 && !component.expandableLimitedList ? t('table.list.more', { count: hidden }) : undefined,
    );
    const iconOf = (item: unknown) => forValue(component.icons, item)?.icon;

    const dateTooltip = $derived.by(() => {
        const moment = items[0];
        if (component.tooltip || !component.dateTooltip || typeof moment !== 'string') return undefined;
        return formatDate(moment, {
            format: component.dateTooltip,
            locale: locale.current,
            timeZone: component.timezone ?? timeZone.current,
            dateStyle: component.dateStyle ?? undefined,
            timeStyle: component.timeStyle ?? undefined,
        })?.text;
    });

    const iconName = $derived.by(() => {
        const own = items.length === 1 ? iconOf(items[0]) : undefined;
        return own ? (component.badge ? undefined : own) : component.icon;
    });
    const after = $derived(component.iconPosition === 'after');
    // The tooltip of a text that the entry cuts stands outside the paragraph, which can't hold it.
    const cuts = $derived(!!(component.words || component.limit));
</script>

{#snippet icon()}
    {#if iconName}
        <Icon
            name={iconName}
            aria-hidden="true"
            class={cn(
                'mt-0.5 size-4 shrink-0',
                component.iconColor ? colorClass(component.iconColor, 'text') : 'text-muted-foreground',
            )}
        />
    {/if}
{/snippet}

{#snippet values()}
    {#if cuts}
        <SharedTips><TextValues {component} items={limited} {more} {linked} {iconOf} /></SharedTips>
    {:else}
        <TextValues {component} items={limited} {more} {linked} {iconOf} />
    {/if}
{/snippet}

{#if items.length === 0}
    <p class="text-sm text-muted-foreground">{component.placeholder ?? '—'}</p>
{:else}
    <div class="flex min-w-0 flex-col items-start gap-1">
        <div class="flex max-w-full min-w-0 items-start gap-1.5 text-foreground">
            {#if !after}{@render icon()}{/if}
            {#if dateTooltip}
                <Tooltip>
                    <TooltipTrigger class="relative min-w-0 hit-area cursor-default text-start">
                        {@render values()}
                    </TooltipTrigger>
                    <TooltipContent>{dateTooltip}</TooltipContent>
                </Tooltip>
            {:else}
                {@render values()}
            {/if}
            {#if after}{@render icon()}{/if}
        </div>
        {#if hidden > 0 && component.expandableLimitedList}
            <Button
                class="-mx-px px-0"
                variant="link"
                size="xs"
                aria-expanded={expanded}
                onclick={() => (expanded = !expanded)}
            >
                {expanded ? t('table.list.show_less') : t('table.list.show_more', { count: hidden })}
            </Button>
        {/if}
    </div>
{/if}
