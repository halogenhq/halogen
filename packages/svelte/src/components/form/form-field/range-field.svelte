<script module lang="ts">
    import { chunks } from '@/components/form/form-chunks';
    import { lazyPart } from '@/lib/lazy';

    const DateRangePickerField = lazyPart(chunks.DateRangePicker, 'DateRangePickerField');
</script>

<script lang="ts">
    import { isBuiltin, type BuiltinComponent, type DateRangePicker } from '@halogenhq/core';
    import { controlProps, onPage } from '@halogenhq/core/form-control';
    import { untrack } from 'svelte';
    import type { RangeEnd } from '@/components/fields/date-range-picker.svelte';
    import { RangeFieldPlaceholder } from '@/components/form/field-placeholder';
    import Suspense from '@/components/suspense.svelte';
    import { useFormField } from '@/lib/use-form-store.svelte';
    import type { FormContext } from './context';

    type Picker = Extract<BuiltinComponent, { component: 'DateTimePicker' }>;

    // Each end is a field of the store, which writes its own column and shows its own error.
    let { component, context }: { component: DateRangePicker; context: FormContext } = $props();
    const store = untrack(() => context.store);
    const pickers = $derived(
        component.children.filter((child): child is Picker => isBuiltin(child) && child.component === 'DateTimePicker'),
    );
    const startField = useFormField(store, () => pickers[0].name);
    const endField = useFormField(store, () => pickers[1].name);

    function endOf(picker: Picker, field: typeof startField.current): RangeEnd {
        const shown = onPage(picker, context.operation, field.state.required);
        return { component: shown, ...controlProps(shown, field, context, false) };
    }
    const start = $derived(endOf(pickers[0], startField.current));
    const end = $derived(endOf(pickers[1], endField.current));
</script>

<Suspense>
    <DateRangePickerField {component} {start} {end} />
    {#snippet fallback()}<RangeFieldPlaceholder {component} />{/snippet}
</Suspense>
