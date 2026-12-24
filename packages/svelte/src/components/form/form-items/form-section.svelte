<script lang="ts">
    import { hasError, type BuiltinComponent } from '@halogenhq/core';
    import { fieldNames } from '@halogenhq/core/form-layout';
    import { untrack } from 'svelte';
    import SectionLayout from '@/components/fields/section.svelte';
    import type { FormContext } from '@/components/form/form-field';
    import { useFormSelector } from '@/lib/use-form-store.svelte';
    import LaidOut from './laid-out.svelte';

    let {
        component,
        context,
    }: { component: Extract<BuiltinComponent, { component: 'Section' }>; context: FormContext } = $props();
    const store = untrack(() => context.store);
    const names = $derived(fieldNames(component.children, context.operation));
    const invalid = useFormSelector(store, (form) => names.some((name) => hasError(form.errors, name)));
    const saves = useFormSelector(store, (form) => form.isEditing);
    const saving = useFormSelector(store, (form) => form.processing || form.uploading);
    const nested = $derived({ ...context, nested: true });
</script>

<SectionLayout
    {component}
    invalid={invalid.current}
    saving={saving.current}
    nested={context.nested}
    onSave={saves.current ? () => store.saveAlone(names) : undefined}
>
    <LaidOut
        components={component.children}
        columns={component.columns}
        context={nested}
        toggleRows={!!component.aside && context.operation !== 'view'}
    />
</SectionLayout>
