<script module lang="ts">
    import { announce } from '@ui-sdk/core';
    import type { ComboboxQueryChangeReason, ListAnnouncement } from '@ui-sdk/svelte/combobox';

    // The list closes as the person moves on from the input, which keeps the text they typed.
    const LEAVING = new Set<ComboboxQueryChangeReason>(['focus-out', 'outside-press', 'window-blur']);
</script>

<script lang="ts">
    import {
        colorClass,
        fieldUrl,
        isBlankText,
        isComposing,
        type FieldProps,
        type SplitKey,
        type TagsInput,
    } from '@halogenhq/core';
    import { suggestedTags, typedTags } from '@halogenhq/core/tags';
    import { useRelatedSearch } from '@/components/fields/select-relationship';
    import { ComboboxEmpty } from '@/components/patterns/combobox-empty';
    import {
        Combobox,
        ComboboxChips,
        ComboboxChipsInput,
        ComboboxContent,
        ComboboxItem,
        ComboboxList,
        useComboboxAnchor,
    } from '@/components/ui/combobox';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import { useListAnnouncement } from '@/lib/use-list-announcement.svelte';
    import ValueChips, { CHIPS_BOX } from './value-chips.svelte';

    let {
        id,
        component,
        value,
        error,
        disabled,
        optionsUrl,
        path,
        recordKey,
        onChange,
        onBlur,
        ariaDescribedBy,
    }: FieldProps<TagsInput> & { optionsUrl: string; path: string; recordKey?: string } = $props();
    const t = useTranslator();
    const results = useListAnnouncement();
    const anchor = useComboboxAnchor();

    const tags = $derived(Array.isArray(value) ? value.map(String) : []);
    let query = $state('');
    const editable = $derived(!disabled && !component.readOnly);

    const found = useRelatedSearch(
        () => ({
            url: fieldUrl(optionsUrl, path, 'options', recordKey),
            preload: false,
            params: {},
            debounce: component.searchDebounce ?? undefined,
        }),
        () => [],
    );
    const suggested = $derived(
        suggestedTags(
            component,
            query,
            found.options.map((option) => option.value),
        ),
    );
    const search = $derived(component.searchResults ? { filter: false as const, status: found.props.status } : {});

    function write(text: string, composing?: boolean) {
        if (component.searchResults && text !== query) found.search(text, { composing });
        query = text;
    }

    // A list without a match refuses nothing where the user may add a tag of their own.
    const announcement = (change: ListAnnouncement) => {
        const isHeard = component.withoutNewTags || change.type === 'removed' || change.loading || change.count > 0;
        return isHeard ? results(change) : '';
    };

    // Says which tags came, since the list has nothing to say about a tag that it doesn't offer.
    function take(next: string[]) {
        const added = next.filter((tag) => !tags.includes(tag));
        if (added.length > 0) announce(t('controls.added', { label: added.join(', ') }));
        onChange(next);
    }

    // Returns what the input takes no tag of, which stays in it until the person moves on.
    function add(typed: string) {
        const { added, unknown } = typedTags(component, typed, tags, suggested);
        if (added.length > 0) take([...tags, ...added]);
        return unknown;
    }

    function split(event: KeyboardEvent) {
        if (!editable || isComposing(event) || !component.splitKeys?.includes(event.key as SplitKey)) return;
        const isTab = event.key === 'Tab';
        if (isTab && isBlankText(query)) return;
        const unknown = add(query);
        if (isTab && unknown.length > 0) return;
        event.preventDefault();
        write(unknown.join(component.separator ?? ''));
    }

    function onQueryChange(typed: string, details: { reason: ComboboxQueryChangeReason; composing?: boolean }) {
        if (LEAVING.has(details.reason)) {
            add(query);
            return write('');
        }
        const { separator } = component;
        const end = separator && !details.composing ? typed.lastIndexOf(separator) : -1;
        if (!separator || end < 0) return write(typed, details.composing);
        write([...add(typed.slice(0, end)), typed.slice(end + separator.length)].join(separator));
    }

    function choose(next: string[]) {
        if (component.maxItems == null || next.length <= component.maxItems) take(next);
    }
</script>

<!-- What the query change leaves in the input stands, so the binding writes nothing. -->
<Combobox
    multiple
    allowCustomValue={!component.withoutNewTags}
    {...search}
    {announcement}
    name={component.name}
    bind:value={() => tags, (next) => choose(next ?? [])}
    bind:query={() => query, () => {}}
    {disabled}
    readOnly={component.readOnly ?? undefined}
    {onQueryChange}
    onOpenChange={(open) => open && component.searchResults && found.open()}
>
    <ComboboxChips {...anchor.props} class={cn(CHIPS_BOX, disabled && 'opacity-50')}>
        <ValueChips
            nameOf={(tag) => tag}
            removeLabel={editable ? (label) => t('forms.fields.tags.remove', { label }) : undefined}
            reorderable={editable && !!component.reorderable}
            buttons={!component.withoutReorderingButtons}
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
    <ComboboxContent
        anchor={anchor.current}
        class={component.withoutNewTags ? undefined : 'not-has-[[role=option]:not([hidden])]:hidden'}
    >
        {#if component.withoutNewTags}
            <ComboboxEmpty>
                {#snippet children(state)}
                    {state.loading
                        ? t('forms.fields.select.searching')
                        : found.failed
                          ? t('forms.fields.select.failed')
                          : (component.emptyMessage ?? t('forms.fields.select.empty'))}
                {/snippet}
            </ComboboxEmpty>
        {/if}
        <ComboboxList>
            {#each suggested as suggestion (suggestion)}
                <ComboboxItem value={suggestion}>{suggestion}</ComboboxItem>
            {/each}
        </ComboboxList>
    </ComboboxContent>
</Combobox>
