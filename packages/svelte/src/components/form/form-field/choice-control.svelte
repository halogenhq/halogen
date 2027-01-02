<script module lang="ts">
    import type { FieldComponent } from '@halogenhq/core';
    import type { Component } from 'svelte';
    import CheckboxListField from '@/components/fields/checkbox-list.svelte';
    import RadioField from '@/components/fields/radio.svelte';
    import ToggleButtonsField from '@/components/fields/toggle-buttons.svelte';

    type Choice = Extract<FieldComponent, { component: 'CheckboxList' | 'Radio' | 'ToggleButtons' }>;

    const FIELDS: Record<Choice['component'], Component<any>> = {
        CheckboxList: CheckboxListField,
        Radio: RadioField,
        ToggleButtons: ToggleButtonsField,
    };
</script>

<script lang="ts">
    import { fieldUrl, type FieldProps } from '@halogenhq/core';
    import { offeredValue, optionsNotice, parentKeys, withGoneOptions } from '@halogenhq/core/choices';
    import { untrack } from 'svelte';
    import { FieldDescription } from '@/components/ui/field';
    import { useTranslator } from '@/lib/i18n';
    import { useDependentOptions } from '@/lib/use-dependent-options.svelte';
    import { useOptionParents } from '@/lib/use-option-parents.svelte';
    import type { FormContext } from './context';

    // With `optionsFrom`, the field shows what the values of those fields offer, and only a choice among them.
    let {
        component,
        value,
        disabled,
        onChange,
        path,
        context,
        ...control
    }: FieldProps<Choice> & { path: string; context: FormContext } = $props();
    const t = useTranslator();

    const parent = useOptionParents(
        untrack(() => context.store),
        () => component.optionsFrom,
    );
    const parents = $derived(parentKeys(component.optionsFrom, parent.value));
    const dependent = useDependentOptions(
        () => (component.optionsFrom ? fieldUrl(context.optionsUrl, path, 'options', context.recordKey) : null),
        () => parents,
        () => value,
        (next) => onChange(next),
    );
    const found = $derived(dependent.current);
    const notice = $derived(found && optionsNotice(found, t, parents === null && !disabled ? parent.label : undefined));
    // One that the user unchecks stays, so that they can check it again.
    const started = untrack(() => value);
    const fixed = $derived(withGoneOptions(component, [started, value]));
    const Field = $derived(FIELDS[component.component]);
</script>

<Field
    {...control}
    component={found ? { ...component, options: found.options } : fixed}
    value={found ? offeredValue(value, found.options) : value}
    disabled={disabled || !!found?.loading}
    {onChange}
    optionsUrl={context.optionsUrl}
    recordKey={context.recordKey}
    {notice}
/>
{#if component.component === 'ToggleButtons' && notice}
    <FieldDescription role={notice.role}>{notice.text}</FieldDescription>
{/if}
