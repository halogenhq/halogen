<script lang="ts">
    import { chosenSummary, placeholder, toList, type FilterOf, type FilterOption } from '@halogenhq/core/filters';
    import { SelectTrigger as BareTrigger } from '@ui-sdk/svelte/select';
    import { Select, SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import CheckboxMark from './checkbox-mark.svelte';
    import { CHECKBOX_ITEM, type FilterProps, type FilterTrigger } from './filter';

    // A select has no use for the `optionsUrl` that every filter is given.

    // The first choice doesn't filter, and neither does a `multiple` filter without a choice.
    let {
        filter,
        value,
        labels,
        labelId,
        options,
        popup,
        onChange,
        trigger,
    }: Omit<FilterProps<FilterOf<'TernaryFilter' | 'TrashedFilter' | 'SelectFilter'>>, 'optionsUrl'> & {
        options: FilterOption[];
    } & { trigger?: FilterTrigger } = $props();

    const t = useTranslator();
    const all = $derived(placeholder(filter, t));
    const multiple = $derived(filter.component === 'SelectFilter' && filter.multiple === true);
    const items = $derived(multiple ? options : [{ value: '', label: all }, ...options]);
    const chosen = $derived(multiple ? toList(value) : typeof value === 'string' ? value : '');

    const change = (next: string | string[] | null) => onChange(next?.length ? next : undefined);

    // As wide as its options rather than a small button.
    const place = $derived(popup ? ({ align: 'start', alignItemWithTrigger: false } as const) : undefined);
</script>

<Select
    {multiple}
    {items}
    placeholder={all}
    value={chosen}
    defaultOpen={popup?.defaultOpen}
    onValueChange={change}
    onOpenChange={(open: boolean) => popup?.onOpenChange?.(open)}
    onOpenChangeComplete={(open: boolean) => popup?.onOpenChangeComplete?.(open)}
>
    {#if popup}
        <BareTrigger aria-label={popup.label}>
            {#snippet render({ props })}
                {@render trigger?.({ props })}
            {/snippet}
        </BareTrigger>
    {:else}
        <!-- UI SDK marks a placeholder only when nothing is selected, and the choice that doesn't filter is selected, so
            the trigger takes the placeholder's tone itself while the table isn't filtered by it. -->
        <SelectTrigger class={cn('w-full', value === undefined && 'text-muted-foreground')} aria-labelledby={labelId}>
            <SelectValue><span class="truncate">{chosenSummary(filter, value, labels, t)}</span></SelectValue>
        </SelectTrigger>
    {/if}
    <SelectContent class={popup && 'w-auto min-w-48'} {...place}>
        <SelectGroup>
            {#each items as item (item.value)}
                <SelectItem class={multiple ? CHECKBOX_ITEM : undefined} value={item.value}>
                    {#if multiple}
                        <CheckboxMark />
                    {/if}
                    {item.label}
                </SelectItem>
            {/each}
        </SelectGroup>
    </SelectContent>
</Select>
