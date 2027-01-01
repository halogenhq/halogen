<script lang="ts">
    import { isCustomField, type CustomField } from '@halogenhq/core';
    import { inShownLocale, isTranslatable, onPage, shownLocales, inGroup } from '@halogenhq/core/form-control';
    import { setContext, untrack } from 'svelte';
    import { FORM_STORE } from '@/components/fields/form-actions';
    import { BuiltinField, HostField, type BuiltinControl } from '@/components/form/form-field';
    import { useTranslator } from '@/lib/i18n';
    import { useFormField, useFormSelector } from '@/lib/use-form-store.svelte';
    import FieldBox from './field-box.svelte';
    import type { ItemProps } from './props';

    let { component, context, ...place }: ItemProps<CustomField | BuiltinControl> = $props();
    const t = useTranslator();
    const store = untrack(() => context.store);
    const field = useFormField(store, () => component.name);
    const locales = useFormSelector(store, shownLocales);
    const shown = $derived(
        inGroup(
            inShownLocale(onPage(component, context.operation, field.current.state.required), locales.current, t),
            context,
        ),
    );
    // The actions of a translatable field write the locale that it shows.
    if (untrack(() => isTranslatable(component))) setContext(FORM_STORE, store);
</script>

<FieldBox {component} state={field.current.state} error={field.current.error} {context} {...place}>
    {#if isCustomField(shown)}
        <HostField component={shown} field={field.current} {context} />
    {:else}
        <BuiltinField component={shown} field={field.current} {context} />
    {/if}
</FieldBox>
