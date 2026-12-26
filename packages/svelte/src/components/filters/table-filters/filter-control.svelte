<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';

    // The controls that only some lists draw load with the first list that has one: the date filter's calendar, the query
    // builder and a custom filter's form.
    const DateFilter = lazyPart(() => import('@/components/filters/date-filter.svelte'), 'DateFilter');
    const QueryBuilderFilter = lazyPart(
        () => import('@/components/filters/query-builder/query-builder.svelte'),
        'QueryBuilderFilter',
    );
    const FormFilter = lazyPart(() => import('@/components/filters/form-filter/form-filter.svelte'), 'FormFilter');
</script>

<script lang="ts">
    import { isBuiltinFilter, isCustomFilter } from '@halogenhq/core/filters';
    import type { FilterProps } from '@/components/filters/filter-select';
    import QueryFilter from '@/components/filters/query-filter.svelte';
    import SelectFilter from '@/components/filters/select-filter.svelte';
    import TernaryFilter from '@/components/filters/ternary-filter.svelte';
    import HostComponent from '@/components/host-component.svelte';
    import Suspense from '@/components/suspense.svelte';
    import { Skeleton } from '@/components/ui/skeleton';
    import { cn } from '@/lib/cn';
    import { hasForm } from './props';

    let { filter, value, applied, form, labels, optionsUrl, onChange }: Omit<FilterProps, 'labelId' | 'popup'> =
        $props();

    const labelId = $props.id();
    const custom = $derived(isCustomFilter(filter) ? filter : null);
    const builtin = $derived(isBuiltinFilter(filter) ? filter : null);
    // A checkbox or a switch has its label beside it instead of above.
    const choice = $derived(builtin?.component === 'QueryFilter' && !hasForm(builtin) ? builtin : null);
    const formed = $derived(builtin?.component === 'QueryFilter' && hasForm(builtin) ? builtin : null);
    const control = $derived({
        value,
        applied,
        form,
        labels,
        optionsUrl,
        labelId,
        onChange,
    });
</script>

{#if choice}
    <div class="flex flex-col justify-end"><QueryFilter {...control} filter={choice} /></div>
{:else if builtin || custom}
    <div class={cn('flex min-w-0 flex-col gap-1.5', filter.component === 'QueryBuilder' && 'col-span-full')}>
        <span class="text-sm font-medium" id={labelId}>{filter.label}</span>
        {#if custom}
            <HostComponent
                name={custom.component}
                props={{ filter: custom, props: custom.props, value, onChange, labelId }}
            >
                {#snippet fallback()}
                    <Skeleton class="h-8 w-full" aria-hidden="true" />
                {/snippet}
            </HostComponent>
        {:else if builtin?.component === 'TernaryFilter' || builtin?.component === 'TrashedFilter'}
            <TernaryFilter {...control} filter={builtin} />
        {:else if builtin?.component === 'SelectFilter'}
            <SelectFilter {...control} filter={builtin} />
        {:else if formed}
            <Suspense>
                <FormFilter {...control} filter={formed} />
                {#snippet fallback()}
                    <Skeleton class="h-8 w-full" aria-hidden="true" />
                {/snippet}
            </Suspense>
        {:else if builtin?.component === 'QueryBuilder'}
            <Suspense>
                <QueryBuilderFilter {...control} filter={builtin} />
                {#snippet fallback()}
                    <Skeleton class="h-24 w-full" aria-hidden="true" />
                {/snippet}
            </Suspense>
        {:else if builtin?.component === 'DateFilter'}
            <Suspense>
                <DateFilter {...control} filter={builtin} />
                {#snippet fallback()}
                    <Skeleton class="h-8 w-full" aria-hidden="true" />
                {/snippet}
            </Suspense>
        {/if}
    </div>
{/if}
