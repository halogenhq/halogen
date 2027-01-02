<script lang="ts">
    import {
        errorId,
        fieldUrl,
        type CheckboxList,
        type CheckboxListOptions,
        type FieldProps,
        type SelectOption,
    } from '@halogenhq/core';
    import { findOptions, optionsNotice, toggleKeys, type OptionsNotice } from '@halogenhq/core/choices';
    import type { ComponentProps } from 'svelte';
    import { FieldHeading, FieldHelperText, LEGEND_ROW } from '@/components/fields/field-label';
    import { Button } from '@/components/patterns/button';
    import { FieldDescription, FieldError, FieldSet } from '@/components/ui/field';
    import { Input } from '@/components/ui/input';
    import { cn } from '@/lib/cn';
    import { useJson } from '@/lib/http.svelte';
    import { useTranslator } from '@/lib/i18n';
    import CheckboxOptions from './checkbox-options.svelte';

    // A value that no option shows, such as a related record that the user can't see, stays in the list. A disabled
    // option keeps its state, checked or not. A relationship's options, and a related value's for the record that
    // `recordKey` names, load under the resource's URL. `notice` stands for the options that the form around the list
    // found for it and that are none.
    let {
        id,
        component,
        value,
        error,
        disabled,
        onChange,
        onBlur,
        ariaDescribedBy,
        optionsUrl,
        recordKey,
        notice,
    }: FieldProps<CheckboxList> & {
        optionsUrl: string;
        recordKey?: string;
        notice?: OptionsNotice | null;
    } = $props();
    const t = useTranslator();

    // A relationship answers its records as options, and a related value the options of the record with their groups and
    // the disabled ones.
    const loads = $derived(component.relationship !== undefined || component.recordOptions === true);
    const loaded = useJson<SelectOption[] | CheckboxListOptions>(() =>
        loads ? fieldUrl(optionsUrl, component.name, 'options', recordKey) : null,
    );
    const source = $derived.by((): Partial<CheckboxListOptions> => {
        if (!loads) return component;
        return Array.isArray(loaded.data) ? { options: loaded.data } : (loaded.data ?? {});
    });

    const missing = $derived.by(() => {
        if (notice || !loads) return notice;
        const { options = [], optionGroups = [] } = source;
        const offered = [...options, ...optionGroups.flatMap((group) => group.options)];
        return optionsNotice({ options: offered, loaded: !loaded.loading, failed: loaded.error !== undefined }, t);
    });

    let search = $state('');
    const { options, optionGroups: groups } = $derived(findOptions(source, search, component.descriptions));
    const shown = $derived([...options, ...groups.flatMap((group) => group.options)]);
    const disabledOptions = $derived(new Set(source.disabledOptions));
    const checked = $derived(Array.isArray(value) ? value.map(String) : []);
    const enabled = (options: SelectOption[]) =>
        options.map((option) => option.value).filter((key) => !disabledOptions.has(key));
    const selectsAll = (options: SelectOption[]) =>
        !!component.bulkToggleable && enabled(options).length > 0 && component.maxItems == null;

    function onCheck(key: string, on: boolean) {
        const others = checked.filter((other) => other !== key);
        onChange(on ? [...others, key] : others);
    }

    const list = $derived({ component, id, checked, disabledOptions, invalid: !!error, disabled, onCheck, onBlur });
</script>

{#snippet selectAll(options: SelectOption[], buttonProps?: ComponentProps<typeof Button>)}
    {#if selectsAll(options)}
        {const keys = $derived(enabled(options))}
        <Button
            type="button"
            variant="link"
            size="sm"
            class="-my-1.5 px-0"
            {disabled}
            onclick={() => onChange(toggleKeys(checked, keys))}
            {...buttonProps}
        >
            {keys.every((key) => checked.includes(key))
                ? t('forms.fields.checkbox_list.deselect_all')
                : t('forms.fields.checkbox_list.select_all')}
        </Button>
    {/if}
{/snippet}

<FieldSet
    data-invalid={!!error}
    class={cn(selectsAll(shown) && [LEGEND_ROW, 'justify-between [&>:not(legend,button)]:basis-full'])}
>
    <FieldHeading {id} {component} legendId={`${id}-legend`} />
    {@render selectAll(shown)}
    {#if component.searchable}
        <Input
            bind:value={search}
            type="search"
            placeholder={t('forms.fields.select.search')}
            aria-label={t('forms.fields.checkbox_list.search', { label: component.label })}
            aria-controls={`${id}-options`}
            {disabled}
        />
    {/if}
    <div
        id={`${id}-options`}
        role="group"
        aria-labelledby={`${id}-legend`}
        aria-describedby={ariaDescribedBy}
        class={cn('flex flex-col gap-4', shown.length === 0 && 'absolute')}
    >
        {#if options.length > 0}<CheckboxOptions {...list} {options} from={0} />{/if}
        {#each groups as group, index (index)}
            {const headingId = $derived(`${id}-group-${index}`)}
            {const buttonId = $derived(`${headingId}-all`)}
            <div class="flex flex-col gap-2">
                <div class="flex items-baseline justify-between gap-4">
                    <p id={headingId} class="text-sm font-medium text-muted-foreground">{group.label}</p>
                    {@render selectAll(group.options, {
                        id: buttonId,
                        'aria-labelledby': `${buttonId} ${headingId}`,
                    })}
                </div>
                <CheckboxOptions
                    {...list}
                    options={group.options}
                    from={shown.indexOf(group.options[0])}
                    role="group"
                    aria-labelledby={headingId}
                />
            </div>
        {/each}
    </div>
    {#if missing}
        <FieldDescription role={missing.role}>{missing.text}</FieldDescription>
    {:else if search.trim() && shown.length === 0}
        <FieldDescription role="status">{t('forms.fields.checkbox_list.empty')}</FieldDescription>
    {/if}
    <FieldHelperText {id} {component} {value} />
    {#if error}<FieldError id={errorId(id)}>{error}</FieldError>{/if}
</FieldSet>
