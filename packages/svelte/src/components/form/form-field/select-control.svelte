<script module lang="ts">
    import { chunks } from '@/components/form/form-chunks';
    import { lazyPart } from '@/lib/lazy';

    const SelectField = lazyPart(chunks.Select, 'SelectField');
</script>

<script lang="ts">
    import {
        siblingChoices,
        type FieldComponent,
        type FieldProps,
        type OptionLabel,
        type SelectOption,
    } from '@halogenhq/core';
    import { untrack } from 'svelte';
    import { useFormSelector } from '@/lib/use-form-store.svelte';
    import { useOptionParents } from '@/lib/use-option-parents.svelte';
    import type { FormContext } from './context';

    type Select = Extract<FieldComponent, { component: 'Select' }>;

    // Options that a live field's hook set, `patched`, replace the select's own, including those it would search or
    // load. What the other items of its list chose may be shown but not chosen.
    let {
        component,
        patched,
        context,
        ...control
    }: FieldProps<Select> & {
        patched?: SelectOption[];
        path: string;
        optionLabel?: OptionLabel;
        context: FormContext;
    } = $props();
    const store = untrack(() => context.store);

    const parent = useOptionParents(store, () => component.optionsFrom);
    const taken = useFormSelector(store, (form) =>
        component.distinctSiblingOptions
            ? siblingChoices(
                  form.siblings.map((sibling) => sibling[component.name]),
                  form.values[component.name],
              )
            : [],
    );
    const shown = $derived.by((): Select => {
        const disabledOptions = [...(component.disabledOptions ?? []), ...taken.current];
        if (!patched) return { ...component, disabledOptions };
        return {
            ...component,
            options: patched,
            optionGroups: [],
            relationship: undefined,
            optionsFrom: undefined,
            optionsSource: undefined,
            disabledOptions,
        };
    });
</script>

<SelectField
    {...control}
    component={shown}
    optionsUrl={context.optionsUrl}
    parentValue={parent.value}
    parentLabel={parent.label}
    recordKey={context.recordKey}
/>
