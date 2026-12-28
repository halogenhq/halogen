<script lang="ts">
    import type { CustomField } from '@halogenhq/core';
    import { isTranslatable } from '@halogenhq/core/form-control';
    import { untrack } from 'svelte';
    import type { BuiltinControl } from '@/components/form/form-field';
    import { useFormSelector } from '@/lib/use-form-store.svelte';
    import LocaleFields from './locale-fields.svelte';
    import OneField from './one-field.svelte';
    import type { ItemProps } from './props';

    let props: ItemProps<CustomField | BuiltinControl> = $props();
    // Fields joined into one control have no room for a second locale.
    const second = useFormSelector(
        untrack(() => props.context.store),
        (form) => (isTranslatable(props.component) && !props.context.fused ? form.secondLocale : null),
    );
</script>

{#if second.current === null}
    <OneField {...props} />
{:else}
    {#key second.current}
        <LocaleFields {...props} second={second.current} />
    {/key}
{/if}
