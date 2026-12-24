<script lang="ts">
    import {
        errorId,
        trim,
        type CheckboxList,
        type CheckboxListOptions,
        type FieldProps,
        type SelectOption,
    } from '@halogenhq/core';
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
    // `recordKey` names, load under the resource's URL.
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
    }: FieldProps<CheckboxList> & { optionsUrl: string; recordKey?: string } = $props();
    const t = useTranslator();

    // A relationship answers its records as options, and a related value the options of the record with their groups and
    // the disabled ones.
    const loads = $derived(component.relationship !== undefined || component.recordOptions === true);
    const loaded = useJson<SelectOption[] | CheckboxListOptions>(
        () => (loads ? `${optionsUrl}/fields/${encodeURIComponent(component.name)}/options` : null),
        {
            params: () => (component.recordOptions && recordKey !== undefined ? { record: recordKey } : undefined),
        },
    );
    const failed = $derived(loads && loaded.error !== undefined);
    const source = $derived.by((): Partial<CheckboxListOptions> => {
        if (!loads) return component;
        return Array.isArray(loaded.data) ? { options: loaded.data } : (loaded.data ?? {});
    });

    let search = $state('');
    const query = $derived(trim(search).toLocaleLowerCase());
    const matches = (options: SelectOption[]) =>
        query ? options.filter((option) => option.label.toLocaleLowerCase().includes(query)) : options;
    const options = $derived(matches(source.options ?? []));
    const groups = $derived(
        (source.optionGroups ?? [])
            .map((group) => ({ ...group, options: matches(group.options) }))
            .filter((group) => group.options.length > 0),
    );
    const shown = $derived([...options, ...groups.flatMap((group) => group.options)]);
    const disabledOptions = $derived(new Set(source.disabledOptions));
    const checked = $derived(Array.isArray(value) ? value.map(String) : []);
    const enabled = $derived(
        shown.filter((option) => !disabledOptions.has(option.value)).map((option) => option.value),
    );
    const allChecked = $derived(enabled.length > 0 && enabled.every((key) => checked.includes(key)));
    const selectsAll = $derived(!!component.bulkToggleable && enabled.length > 0 && component.maxItems == null);

    function onCheck(key: string, on: boolean) {
        const others = checked.filter((other) => other !== key);
        onChange(on ? [...others, key] : others);
    }

    function checkAll() {
        onChange(
            allChecked
                ? checked.filter((key) => !enabled.includes(key))
                : [...checked, ...enabled.filter((key) => !checked.includes(key))],
        );
    }

    const list = $derived({ component, id, checked, disabledOptions, invalid: !!error, disabled, onCheck, onBlur });
</script>

<FieldSet
    data-invalid={!!error}
    class={cn(selectsAll && [LEGEND_ROW, 'justify-between [&>:not(legend,button)]:basis-full'])}
>
    <FieldHeading {id} {component} legendId={`${id}-legend`} />
    {#if selectsAll}
        <Button type="button" variant="link" size="sm" class="-my-1.5 px-0" {disabled} onclick={checkAll}>
            {allChecked ? t('forms.fields.checkbox_list.deselect_all') : t('forms.fields.checkbox_list.select_all')}
        </Button>
    {/if}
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
        class="flex flex-col gap-4"
    >
        {#if options.length > 0}<CheckboxOptions {...list} {options} from={0} />{/if}
        {#each groups as group, index (index)}
            <div class="flex flex-col gap-2">
                <p id={`${id}-group-${index}`} class="text-sm font-medium text-muted-foreground">{group.label}</p>
                <CheckboxOptions
                    {...list}
                    options={group.options}
                    from={shown.indexOf(group.options[0])}
                    role="group"
                    aria-labelledby={`${id}-group-${index}`}
                />
            </div>
        {/each}
    </div>
    {#if query && shown.length === 0}
        <FieldDescription role="status">{t('forms.fields.checkbox_list.empty')}</FieldDescription>
    {/if}
    {#if failed}
        <FieldDescription role="alert">{t('forms.fields.select.failed')}</FieldDescription>
    {:else if loads && !loaded.loading && !query && shown.length === 0}
        <FieldDescription>{t('forms.fields.select.empty')}</FieldDescription>
    {/if}
    <FieldHelperText {id} {component} {value} />
    {#if error}<FieldError id={errorId(id)}>{error}</FieldError>{/if}
</FieldSet>
