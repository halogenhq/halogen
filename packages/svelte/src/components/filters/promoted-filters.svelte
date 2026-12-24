<script lang="ts">
    import type { Filter, FilterValue } from '@halogenhq/core';
    import { indicatorOf, isOnOff } from '@halogenhq/core/filters';
    import CheckIcon from '@lucide/svelte/icons/check';
    import ChevronDownIcon from '@lucide/svelte/icons/chevron-down';
    import XIcon from '@lucide/svelte/icons/x';
    import QuickFilter from '@/components/filters/quick-filter.svelte';
    import type { FiltersProps } from '@/components/filters/table-filters';
    import { Button } from '@/components/patterns/button';
    import { ButtonGroup } from '@/components/ui/button-group';
    import { useTranslator } from '@/lib/i18n';

    // Each applies as it changes, and says what it keeps in place of its chip.
    let {
        filters,
        values,
        labels,
        forms,
        optionsUrl,
        onApply,
    }: Pick<FiltersProps, 'values' | 'labels' | 'forms' | 'optionsUrl' | 'onApply'> & { filters: Filter[] } = $props();

    const t = useTranslator();
    const shown = $derived(
        filters.map((filter) => {
            const value = values[filter.name];
            const label = value === undefined ? filter.label : indicatorOf(filter, value, labels[filter.name] ?? {}, t);
            return { filter, value, label, isOn: value !== undefined };
        }),
    );

    function change(name: string, value: FilterValue | undefined) {
        const { [name]: _, ...rest } = values;
        onApply(value === undefined ? rest : { ...rest, [name]: value });
    }

    function clear(name: string, event: MouseEvent) {
        (event.currentTarget as HTMLElement).parentElement?.querySelector('button')?.focus();
        change(name, undefined);
    }
</script>

{#each shown as { filter, value, label, isOn } (filter.name)}
    {#if isOnOff(filter)}
        <Button
            class="min-w-0 shrink"
            variant={isOn ? 'secondary' : 'outline'}
            aria-pressed={isOn}
            onclick={() => change(filter.name, isOn ? undefined : '1')}
        >
            {#if isOn}
                <CheckIcon aria-hidden="true" />
            {/if}
            <span class="truncate">{filter.label}</span>
        </Button>
    {:else}
        <!-- The hidden input that the filter's select puts after its button would keep the group's rounded end. -->
        <ButtonGroup class="min-w-0 [&>button:last-of-type]:rounded-e-lg!" aria-label={filter.label}>
            <QuickFilter
                {filter}
                {value}
                labels={labels[filter.name] ?? {}}
                form={forms?.[filter.name]}
                {optionsUrl}
                {label}
                onChange={(next) => change(filter.name, next)}
            >
                {#snippet trigger({ props })}
                    <Button class="max-w-48 min-w-0 shrink" variant="outline" {...props}>
                        <span class="truncate">{label}</span>
                        <ChevronDownIcon class="text-muted-foreground" aria-hidden="true" />
                    </Button>
                {/snippet}
            </QuickFilter>
            {#if isOn}
                <Button
                    variant="outline"
                    size="icon"
                    aria-label={t('table.filters.remove', { indicator: label })}
                    onclick={(event: MouseEvent) => clear(filter.name, event)}
                >
                    <XIcon aria-hidden="true" />
                </Button>
            {/if}
        </ButtonGroup>
    {/if}
{/each}
