<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';

    // The searching list, with its sheet and its virtual rows, loads with the first list that has a filter that searches.
    const FilterCombobox = lazyPart(
        () => import('@/components/filters/filter-combobox/filter-combobox.svelte'),
        'FilterCombobox',
    );
</script>

<script lang="ts">
    import { searchesOptions, selectOptions, type FilterOf } from '@halogenhq/core/filters';
    import { FilterSelect, type FilterProps, type FilterTrigger } from '@/components/filters/filter-select';
    import Suspense from '@/components/suspense.svelte';
    import { Skeleton } from '@/components/ui/skeleton';
    import { useTranslator } from '@/lib/i18n';

    let {
        filter,
        value,
        labels,
        labelId,
        optionsUrl,
        popup,
        onChange,
        trigger,
    }: FilterProps<FilterOf<'SelectFilter'>> & { trigger?: FilterTrigger } = $props();

    const t = useTranslator();
    const options = $derived(selectOptions(filter, t));
    const control = $derived({ filter, value, labels, labelId, popup, options });
</script>

{#if !searchesOptions(filter, options)}
    <FilterSelect {...control} {onChange} {trigger} />
{:else}
    <Suspense>
        <FilterCombobox {...control} {optionsUrl} {onChange} {trigger} />
        {#snippet fallback()}
            {#if trigger}
                {@render trigger({ props: {} })}
            {:else}
                <Skeleton class="h-8 w-full" aria-hidden="true" />
            {/if}
        {/snippet}
    </Suspense>
{/if}
