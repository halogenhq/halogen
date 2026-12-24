<script lang="ts">
    import { errorId, type FieldProps, type OptionLabels, type Select, type SelectOption } from '@halogenhq/core';
    import { toKey, toKeys, toList } from '@halogenhq/core/choices';
    import { codeName, codeOptions } from '@halogenhq/core/codes';
    import type { FormDataConvertible } from '@inertiajs/core';
    import { booleanOptions } from '@/components/fields/boolean-options';
    import { FieldHeading, FieldHelperText, useLabelInside } from '@/components/fields/field-label';
    import type { Choice } from '@/components/fields/select-parts';
    import { RelationshipMultiple, RelationshipSingle, type Related } from '@/components/fields/select-relationship';
    import { Field, FieldDescription, FieldError } from '@/components/ui/field';
    import { useLanguage, useTranslator } from '@/lib/i18n';
    import PlainMultiple from './plain-multiple.svelte';
    import PlainSingle from './plain-single.svelte';
    import SearchableMultiple from './searchable-multiple.svelte';
    import SearchableSingle from './searchable-single.svelte';
    import { useDependentOptions } from './use-dependent-options.svelte';

    // `null` stands for no choice, and a multiple select writes `[]` once it is cleared.
    let {
        id,
        component,
        value,
        error,
        disabled,
        onChange,
        onBlur,
        ariaDescribedBy,
        path,
        optionsUrl,
        optionLabel,
        parentValue,
        parentLabel,
        recordKey,
    }: FieldProps<Select> & {
        // The field's path in the form's schema, which its option searches name it by: its name, or in a list's items, a
        // path such as `sections.story.post_id`, which every item shares.
        path?: string;
        // The URL of the form's owner, such as a resource or an action, under which a relationship or dependent select
        // loads its options.
        optionsUrl: string;
        // Names the records that the value starts with, which the edit page preloads.
        optionLabel?: OptionLabels[string];
        // The value that a dependent select's options depend on, or the list of those that its `optionsFrom` names.
        parentValue?: FormDataConvertible;
        // The first of those fields' label.
        parentLabel?: string;
        // Goes with the searches of a relationship select that ignores the record being edited.
        recordKey?: string;
    } = $props();
    const t = useTranslator();
    const language = useLanguage();

    // A relationship select's records, and a search-results select's options, come from the server as the user types.
    const remote = $derived(!!component.relationship || !!component.searchResults);
    const fieldUrl = $derived(`${optionsUrl}/fields/${encodeURIComponent(path ?? component.name)}`);
    const url = $derived(`${fieldUrl}/options`);
    // A boolean select sends `true` and `false` rather than their keys.
    const change = (next: FormDataConvertible) =>
        onChange(component.boolean && typeof next === 'string' ? next === 'true' : next);

    const parents = $derived(typeof component.optionsFrom === 'string' ? toKey(parentValue) : toKeys(parentValue));
    const dependent = useDependentOptions(
        () => (component.optionsFrom && !remote ? url : null),
        () => parents,
        () => value,
        change,
    );
    // A search for the options of other fields' values has nothing to find while one of them has none.
    const searchesNothing = $derived(remote && !!component.optionsFrom && parents === null);
    const waiting = $derived(searchesNothing && !disabled && !!parentLabel);

    const codes = $derived(component.optionsSource && codeOptions(component.optionsSource, language.current));
    const ungrouped = $derived<SelectOption[]>(
        component.boolean
            ? booleanOptions(t)
            : (dependent.current?.options ?? codes?.preferred ?? component.options ?? []),
    );
    const optionGroups = $derived(codes ? [{ label: '', options: codes.others }] : (component.optionGroups ?? []));
    const options = $derived([...ungrouped, ...optionGroups.flatMap((group) => group.options)]);
    const groups = $derived(
        optionGroups.length === 0
            ? null
            : [
                  ...(ungrouped.length > 0 ? [{ label: '', items: ungrouped }] : []),
                  ...optionGroups.map((group) => ({ label: group.label, items: group.options })),
              ],
    );

    // Chips take the start of their box, and a prefix the place before it.
    const hasAffixes = $derived(
        !!(component.prefix || component.prefixIcon || component.suffix || component.suffixIcon),
    );
    const hasChips = $derived(!!component.multiple && (remote || !!component.searchable || !!component.reorderable));
    const isInside = useLabelInside(() => component);
    const labelInside = $derived(isInside.current && !hasAffixes && !hasChips);

    function labelOf(key: string) {
        const option = options.find((option) => option.value === key);
        if (option) return option.label;
        const source = component.optionsSource;
        return source ? codeName(source.kind, key, language.current, source.codes) : key;
    }

    const placeholder = $derived.by(() => {
        if (waiting) return t('forms.fields.select.waiting', { label: parentLabel! });
        return component.placeholder ?? (disabled || component.readOnly ? '—' : t('forms.fields.select.placeholder'));
    });

    const choice = $derived<Choice>({
        name: component.name,
        id,
        options,
        groups,
        codes: !!codes,
        label: labelOf,
        disabledOptions: component.disabledOptions ?? [],
        maxItems: component.maxItems ?? null,
        reorderable: !!component.reorderable && !component.relationship,
        required: component.required,
        clearable: !!component.nullable && !component.required && !component.withoutSelectablePlaceholder,
        disabled: disabled || !!dependent.current?.loading || searchesNothing,
        readOnly: !!component.readOnly,
        placeholder,
        waiting,
        invalid: !!error,
        describedBy: ariaDescribedBy,
        labelInside: labelInside ? component.label : undefined,
        affixes: component,
        messages: {
            loading: t('forms.fields.select.searching'),
            failed: t('forms.fields.select.failed'),
            empty: component.emptyMessage ?? t('forms.fields.select.empty'),
        },
        side: component.position ?? undefined,
    });

    // Until its options first load, a dependent select shows no choice rather than the bare value.
    const shown = $derived(dependent.current && !dependent.current.loaded ? null : value);

    const related = $derived.by((): Related => {
        const { relationship, optionsFrom, typeModals } = component;
        const editable = !disabled && !component.readOnly;
        // A polymorphic relation's record select opens the modals of the type that its type field holds.
        const kind = typeModals && typeof parents === 'string' ? parents : null;
        const modals = typeModals ? (kind === null ? undefined : typeModals[kind]) : component;
        return {
            url,
            preload: !!relationship?.preload,
            params: {
                ...(relationship?.ignoreRecord && recordKey !== undefined ? { record: recordKey } : {}),
                ...(remote && optionsFrom && parents !== null ? { parent: parents } : {}),
            },
            debounce: component.searchDebounce ?? undefined,
            optionForm: {
                url: `${fieldUrl}/option-form`,
                query: kind === null ? '' : `?${new URLSearchParams({ parent: kind }).toString()}`,
                create: !!modals?.createOptionForm && editable,
                edit: !!modals?.editOptionForm && editable,
                label: component.label,
                titleAttribute: relationship?.titleAttribute,
            },
            table: { url: `${fieldUrl}/table`, show: !!modals?.tableSelect && editable, label: component.label },
        };
    });
    // The options that were found and the labels that they gave are of the values that they were searched for.
    const search = $derived(JSON.stringify(related.params));

    const single = $derived({ choice, value: toKey(shown), onChange: change, onBlur });
    const multiple = $derived({ choice, value: toList(shown), onChange: change, onBlur });
</script>

<Field data-invalid={!!error} data-disabled={disabled || undefined}>
    {#if !labelInside}<FieldHeading {id} {component} />{/if}
    {#if remote}
        {#key search}
            {#if component.multiple}
                <RelationshipMultiple {...multiple} labels={Array.isArray(optionLabel) ? optionLabel : []} {related} />
            {:else}
                <RelationshipSingle
                    {...single}
                    label={typeof optionLabel === 'string' ? optionLabel : undefined}
                    {related}
                />
            {/if}
        {/key}
    {:else if component.multiple}
        <!-- Its chips are what the user orders, which a select without a search doesn't draw. -->
        {#if component.searchable || choice.reorderable}
            <SearchableMultiple {...multiple} />
        {:else}
            <PlainMultiple {...multiple} />
        {/if}
    {:else if component.searchable}
        <SearchableSingle {...single} />
    {:else}
        <PlainSingle {...single} />
    {/if}
    <FieldHelperText {id} {component} {value} />
    {#if dependent.current?.failed}
        <FieldDescription role="alert">{t('forms.fields.select.failed')}</FieldDescription>
    {/if}
    {#if error}<FieldError id={errorId(id)}>{error}</FieldError>{/if}
</Field>
