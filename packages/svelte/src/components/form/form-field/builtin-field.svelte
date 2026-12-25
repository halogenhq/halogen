<script lang="ts">
    import { isPresented, type FieldSnapshot } from '@halogenhq/core';
    import { isControlDisabled, showsReadOnly } from '@halogenhq/core/form-control';
    import BrowserSuspense from '@/components/browser-suspense.svelte';
    import FieldFrame from '@/components/fields/field-frame.svelte';
    import { useControlLabelInside } from '@/components/fields/field-label';
    import { FramedPlaceholder } from '@/components/form/field-placeholder';
    import Suspense from '@/components/suspense.svelte';
    import { EDITORS, GROUPS, STATIC, type BuiltinControl, type FormContext } from './context';
    import FieldControl from './field-control.svelte';
    import FieldPlaceholder from './field-placeholder.svelte';

    // The field draws its words around the control, whose placeholder holds its place while its chunk loads.
    let { component, field, context }: { component: BuiltinControl; field: FieldSnapshot; context: FormContext } =
        $props();
    const labelInside = useControlLabelInside(() => component);
    const id = $derived((context.idPrefix ?? '') + component.name);
    const disabled = $derived(isControlDisabled(component, field.state, context.operation, !showsReadOnly(component)));
    // An entry draws its own label, and a slider's stands in one row with its value.
    const isWhole = $derived(
        (context.operation === 'view' && isPresented(component)) || component.component === 'Slider',
    );
    const Boundary = $derived(EDITORS.has(component.component) ? BrowserSuspense : Suspense);
</script>

{#if isWhole}
    <Suspense>
        <FieldControl {component} {field} {context} />
        {#snippet fallback()}<FieldPlaceholder {id} {component} />{/snippet}
    </Suspense>
{:else if STATIC.has(component.component)}
    <FieldControl {component} {field} {context} />
{:else}
    <FieldFrame
        {id}
        {component}
        value={field.value}
        error={field.error}
        {disabled}
        labelInside={labelInside.current}
        group={GROUPS.has(component.component)}
    >
        <Boundary>
            <FieldControl {component} {field} {context} />
            {#snippet fallback()}
                <FramedPlaceholder {component} value={field.value} {disabled} labelInside={labelInside.current} />
            {/snippet}
        </Boundary>
    </FieldFrame>
{/if}
