<script lang="ts">
    import type { CustomField } from '@halogenhq/core';
    import { untrack } from 'svelte';
    import type { BuiltinControl } from '@/components/form/form-field';
    import { cn } from '@/lib/cn';
    import { useFormSelector } from '@/lib/use-form-store.svelte';
    import OneField from './one-field.svelte';
    import type { ItemProps } from './props';

    // The field in the form's locale and in the `second` one, side by side where the row has room for both. The row is
    // the form's whole width, whatever part of it the field takes alone.
    let {
        component,
        context,
        second,
        class: className,
        style,
    }: ItemProps<CustomField | BuiltinControl> & { second: string } = $props();
    const store = untrack(() => context.store);
    const hidden = useFormSelector(store, () => store.getField(component.name).state.hidden);
    const beside = $derived({
        ...context,
        store: store.inLocale(second),
        idPrefix: `${context.idPrefix ?? ''}${second}.`,
    });
</script>

<div
    hidden={hidden.current}
    data-halogen-locales=""
    class={cn('@container/locales min-w-0', className, 'col-span-full!')}
    {style}
>
    <div class="grid items-start gap-x-4 gap-y-5 @lg/locales:grid-cols-2">
        <OneField {component} {context} />
        <OneField {component} context={beside} />
    </div>
</div>
