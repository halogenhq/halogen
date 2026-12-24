<script module lang="ts">
    import { chunks } from '@/components/form/form-chunks';
    import { lazyPart } from '@/lib/lazy';

    const WizardLayout = lazyPart(chunks.Wizard, 'WizardLayout');
</script>

<script lang="ts">
    import type { BuiltinComponent, Component } from '@halogenhq/core';
    import { untrack } from 'svelte';
    import type { FormContext } from '@/components/form/form-field';
    import Suspense from '@/components/suspense.svelte';
    import { useFormSelector } from '@/lib/use-form-store.svelte';
    import LaidOut from './laid-out.svelte';
    import LayoutPlaceholder from './layout-placeholder.svelte';
    import { isStep, useFormParts } from './use-form-parts.svelte';

    let {
        component,
        context,
    }: { component: Extract<BuiltinComponent, { component: 'Wizard' }>; context: FormContext } = $props();
    const store = untrack(() => context.store);
    const parts = useFormParts(
        () => component.children as Component[],
        isStep,
        () => context,
    );
    const steps = $derived(parts.current.map(({ part, fields, errors }) => ({ step: part, fields, errors })));
    const validating = useFormSelector(store, (form) => form.validating);
    const processing = useFormSelector(store, (form) => form.processing);
</script>

<Suspense>
    <WizardLayout
        {component}
        operation={context.operation}
        {steps}
        validate={store.validate}
        validating={validating.current}
        processing={processing.current}
    >
        {#snippet step(shown)}<LaidOut components={shown.children} columns={shown.columns} {context} />{/snippet}
    </WizardLayout>
    {#snippet fallback()}<LayoutPlaceholder />{/snippet}
</Suspense>
