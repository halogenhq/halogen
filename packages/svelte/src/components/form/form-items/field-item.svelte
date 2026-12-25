<script lang="ts">
    import { isCustomField, type CustomField } from '@halogenhq/core';
    import { onPage } from '@halogenhq/core/form-control';
    import { untrack } from 'svelte';
    import { BuiltinField, HostField, inGroup, type BuiltinControl } from '@/components/form/form-field';
    import { useFormField } from '@/lib/use-form-store.svelte';
    import FieldBox from './field-box.svelte';
    import type { ItemProps } from './props';

    let { component, context, ...place }: ItemProps<CustomField | BuiltinControl> = $props();
    const field = useFormField(
        untrack(() => context.store),
        () => component.name,
    );
    const shown = $derived(inGroup(onPage(component, context.operation, field.current.state.required), context));
</script>

<FieldBox {component} state={field.current.state} error={field.current.error} {context} {...place}>
    {#if isCustomField(shown)}
        <HostField component={shown} field={field.current} {context} />
    {:else}
        <BuiltinField component={shown} field={field.current} {context} />
    {/if}
</FieldBox>
