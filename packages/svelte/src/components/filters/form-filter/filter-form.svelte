<script lang="ts">
    import { sameJson } from '@halogenhq/core';
    import { formFilterState, formFilterValue } from '@halogenhq/core/filters';
    import { untrack } from 'svelte';
    import type { FilterProps } from '@/components/filters/filter-select';
    import FormRenderer from '@/components/form/form-renderer.svelte';
    import { useFormSelector, useFormStore } from '@/lib/use-form-store.svelte';
    import type { FormQueryFilter } from './filter';

    let { filter, value, applied, form: held, labelId, optionsUrl, onChange }: FilterProps<FormQueryFilter> = $props();

    // The form starts again for a value that comes from elsewhere, so what it holds is read once.
    const { record, optionLabels } = untrack(() => formFilterState(value, applied, held));
    const store = useFormStore(() => ({ components: filter.form.components, operation: 'create', record }));
    const submitted = useFormSelector(store, (form) => form.submitted);
    $effect(() => {
        const next = formFilterValue(submitted.current);
        // A decoded value may read otherwise than the text that it came from, as 5 and "05" do.
        untrack(() => onChange(sameJson(next, formFilterValue(record)) ? value : next));
    });
</script>

<div role="group" aria-labelledby={labelId}>
    <FormRenderer
        {store}
        resourceUrl={`${optionsUrl}/filters/${encodeURIComponent(filter.name)}`}
        {optionLabels}
        columns={filter.form.columns}
    />
</div>
