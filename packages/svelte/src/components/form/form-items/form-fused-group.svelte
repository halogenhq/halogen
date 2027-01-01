<script lang="ts">
    import { hasError, type BuiltinComponent } from '@halogenhq/core';
    import { fieldNames } from '@halogenhq/core/form-layout';
    import { rowColumns } from '@halogenhq/core/grid';
    import { isBlank } from '@halogenhq/core/table';
    import { untrack } from 'svelte';
    import type { FormContext } from '@/components/form/form-field';
    import { FusedGroupLayout } from '@/components/layouts/fused-group';
    import { useFormSelector } from '@/lib/use-form-store.svelte';
    import OwnColumns from './own-columns.svelte';

    let {
        component,
        context,
    }: { component: Extract<BuiltinComponent, { component: 'FusedGroup' }>; context: FormContext } = $props();
    const store = untrack(() => context.store);
    const names = $derived(fieldNames(component.children, context.operation));
    const errors = useFormSelector(store, (form) =>
        names.flatMap((name) => (hasError(form.errors, name) ? [form.errors[name]] : [])),
    );
    const blank = useFormSelector(store, (form) => names.every((name) => isBlank(form.values[name])));
    const fused = $derived({ ...context, fused: true });
</script>

<FusedGroupLayout {component} errors={errors.current} readOnly={context.operation === 'view'} blank={blank.current}>
    <OwnColumns components={component.children} columns={rowColumns(component)} context={fused} />
</FusedGroupLayout>
