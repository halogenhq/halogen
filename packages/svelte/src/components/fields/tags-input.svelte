<script module lang="ts">
    import type { ComboboxQueryChangeReason } from '@ui-sdk/svelte/combobox';

    // The list closes as the person moves on from the input, which keeps the text they typed.
    const LEAVING = new Set<ComboboxQueryChangeReason>(['focus-out', 'outside-press', 'window-blur']);
</script>

<script lang="ts">
    import {
        colorClass,
        errorId,
        isBlankText,
        trim,
        type FieldProps,
        type SplitKey,
        type TagsInput,
    } from '@halogenhq/core';
    import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
    import {
        Combobox,
        ComboboxChips,
        ComboboxChipsInput,
        ComboboxContent,
        ComboboxItem,
        ComboboxList,
        useComboboxAnchor,
    } from '@/components/ui/combobox';
    import { Field, FieldError } from '@/components/ui/field';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import { useListAnnouncement } from '@/lib/use-list-announcement.svelte';
    import ValueChips, { CHIPS_BOX } from './value-chips.svelte';

    let { id, component, value, error, disabled, onChange, onBlur, ariaDescribedBy }: FieldProps<TagsInput> = $props();
    const t = useTranslator();
    const announcement = useListAnnouncement();
    const anchor = useComboboxAnchor();

    const tags = $derived(Array.isArray(value) ? value.map(String) : []);
    let query = $state('');
    const editable = $derived(!disabled && !component.readOnly);

    // Splits `typed` at the separator, and keeps `rest` in the input.
    function add(typed: string, rest = '') {
        const { separator, maxItems } = component;
        const added = (separator ? typed.split(separator) : [typed])
            .map(trim)
            .filter((tag, index, all) => tag !== '' && !tags.includes(tag) && all.indexOf(tag) === index)
            .slice(0, maxItems == null ? undefined : Math.max(0, maxItems - tags.length));
        query = rest;
        if (added.length > 0) onChange([...tags, ...added]);
    }

    function split(event: KeyboardEvent) {
        if (!editable || event.isComposing || !component.splitKeys?.includes(event.key as SplitKey)) return;
        if (event.key === 'Tab' && isBlankText(query)) return;
        event.preventDefault();
        add(query);
    }

    function onQueryChange(typed: string, details: { reason: ComboboxQueryChangeReason; composing?: boolean }) {
        if (LEAVING.has(details.reason)) return add(query);
        const { separator } = component;
        const end = separator && !details.composing ? typed.lastIndexOf(separator) : -1;
        if (!separator || end < 0) return void (query = typed);
        add(typed.slice(0, end), typed.slice(end + separator.length));
    }

    function choose(next: string[]) {
        if (component.maxItems == null || next.length <= component.maxItems) onChange(next);
    }
</script>

<Field data-invalid={!!error} data-disabled={disabled || undefined}>
    <FieldHeading {id} {component} />
    <!-- What the query change leaves in the input stands, so the binding writes nothing. -->
    <Combobox
        multiple
        allowCustomValue
        {announcement}
        name={component.name}
        bind:value={() => tags, (next) => choose(next ?? [])}
        bind:query={() => query, () => {}}
        {disabled}
        readOnly={component.readOnly ?? undefined}
        {onQueryChange}
    >
        <ComboboxChips {...anchor.props} class={cn(CHIPS_BOX, disabled && 'opacity-50')}>
            <ValueChips
                nameOf={(tag) => tag}
                removeLabel={editable ? (label) => t('forms.fields.tags.remove', { label }) : undefined}
                reorderable={editable && !!component.reorderable}
                buttons={!!component.reorderableWithButtons}
                class={component.color ? colorClass(component.color, 'subtle') : undefined}
                onReorder={onChange}
            >
                {#snippet children(tag)}{component.tagPrefix}{tag}{component.tagSuffix}{/snippet}
            </ValueChips>
            <ComboboxChipsInput
                {id}
                placeholder={editable ? (component.placeholder ?? t('forms.fields.tags.placeholder')) : undefined}
                enterkeyhint="enter"
                aria-invalid={!!error}
                aria-describedby={ariaDescribedBy}
                class="placeholder:text-muted-foreground max-md:text-base"
                onkeydown={split}
                onblur={onBlur}
            />
        </ComboboxChips>
        <ComboboxContent anchor={anchor.current}>
            <ComboboxList>
                {#each component.suggestions ?? [] as suggestion (suggestion)}
                    <ComboboxItem value={suggestion}>{suggestion}</ComboboxItem>
                {/each}
            </ComboboxList>
        </ComboboxContent>
    </Combobox>
    <FieldHelperText {id} {component} {value} />
    {#if error}<FieldError id={errorId(id)}>{error}</FieldError>{/if}
</Field>
