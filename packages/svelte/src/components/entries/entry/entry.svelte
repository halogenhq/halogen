<script module lang="ts">
    import type { Alignment } from '@halogenhq/core';
    import { ENTRY_LABEL } from '@halogenhq/core/value-look';

    // A value lies in a flex box, which `items-*` aligns, and its text lines, which `text-*` aligns.
    const ALIGNMENTS: Record<Alignment, string> = {
        start: 'items-start text-start',
        center: 'items-center text-center',
        end: 'items-end text-end',
    };
</script>

<script lang="ts">
    import {
        entryOnRecord,
        isCustomEntry,
        isSafeUrl,
        peekUrl,
        type CustomEntry,
        type EntryAction,
        type EntryComponent,
    } from '@halogenhq/core';
    import type { Snippet } from 'svelte';
    import type { EntrySchema } from '@/components/entries/repeatable-entry';
    import { CopyButton } from '@/components/entries/text-entry';
    import FallbackLocale from '@/components/patterns/fallback-locale.svelte';
    import { Peek } from '@/components/peek';
    import { Field, FieldDescription, FieldTitle } from '@/components/ui/field';
    import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
    import { cn } from '@/lib/cn';
    import EntryContent from './entry-content.svelte';
    import EntryLink from './entry-link.svelte';
    import EntryRow from './entry-row.svelte';

    // An entry has no control and no value in a form store. An inline label keeps a column of one width, which keeps
    // the values of an infolist's inline entries in line; a tooltip's trigger is the value's link, or a button around
    // it.
    let {
        component: declared,
        value,
        url,
        values,
        nested,
        fallback,
        idPrefix = '',
        schema,
        suffixAction,
    }: {
        component: EntryComponent | CustomEntry;
        value: unknown;
        // As the server gave the entry on this record.
        url?: string;
        // What holds the entry's value, as the record or an item, with what the entry has on it: a maximum, a currency,
        // a color, an icon or a tooltip.
        values?: Readonly<Record<string, unknown>>;
        // Whether the entry sits inside a card, where a repeatable entry's items are rows rather than cards of their
        // own.
        nested?: boolean;
        // The locale that a translatable entry's value came from, where the page's content locale has none.
        fallback?: string;
        // Starts the ids of an entry in a list's item, such as `speakers.0.`.
        idPrefix?: string;
        // Only an infolist renders a repeatable entry's children.
        schema?: EntrySchema;
        // Only a record's View page runs a suffix action.
        suffixAction?: Snippet<[EntryAction]>;
    } = $props();

    const component = $derived(entryOnRecord(declared, value, values));
    const labelId = $derived(`${idPrefix}${component.name}-label`);
    const href = $derived(url && isSafeUrl(url) ? url : undefined);
    const newTab = $derived(!!component.openUrlInNewTab);
    const opensFiles = $derived(
        component.component === 'FileEntry' || ('openable' in component && component.openable === true),
    );
    const holdsControl = $derived(
        !!href ||
            !!component.tooltip ||
            opensFiles ||
            ('html' in component && !!component.html) ||
            ('phone' in component && !!component.phone),
    );
    const copyable = $derived(!isCustomEntry(component) && 'copyable' in component && !!component.copyable);
    const suffix = $derived(
        suffixAction && !isCustomEntry(component) && component.suffixAction?.state ? component.suffixAction : undefined,
    );
</script>

{#snippet content()}
    <EntryContent {component} {value} {values} {nested} {schema} linked={!!href || !!component.tooltip} />
{/snippet}

<!-- A button can't hold the files' own. -->
{#snippet around({ props }: { props: object })}
    {#if href}
        <EntryLink {...props} url={href} {newTab}>{@render content()}</EntryLink>
    {:else}
        <div {...props}>{@render content()}</div>
    {/if}
{/snippet}

{#snippet beside()}
    {#if fallback}<FallbackLocale locale={fallback} />{/if}
    {#if copyable}<CopyButton label={component.label} {value} />{/if}
    {#if suffix}{@render suffixAction?.(suffix)}{/if}
{/snippet}

<!-- An inline label sits beside the value once their grid is `sm` wide, as one of a form does. It keeps its column, level
with the value's first line. -->
<Field role="group" aria-labelledby={labelId} class={cn('gap-1', component.inlineLabel && '@sm:flex-row @sm:gap-2')}>
    <FieldTitle
        id={labelId}
        class={cn(
            ENTRY_LABEL,
            component.hiddenLabel && 'sr-only',
            component.inlineLabel && '@sm:w-1/3! @sm:max-w-40 @sm:flex-none @sm:pt-0.5',
        )}
    >
        {component.label}
    </FieldTitle>
    <div
        class={cn(
            'flex min-w-0 flex-1 flex-col gap-1',
            (component.component === 'ImageEntry' || component.component === 'ColorEntry') && '@container',
            component.alignment && ALIGNMENTS[component.alignment],
        )}
    >
        <EntryRow beside={(copyable || !!suffix || !!fallback) && beside} fills={component.component === 'CodeEntry'}>
            <Peek url={values && peekUrl(values, component.name)} label={component.label} beside={holdsControl}>
                {#if component.tooltip}
                    <!-- A tooltip shows on hover and on focus of its trigger, which it describes: the value's link, or a
                    button. -->
                    <Tooltip>
                        <TooltipTrigger
                            class={href ? undefined : 'relative block min-w-0 hit-area cursor-default text-start'}
                            render={href || opensFiles ? around : undefined}
                        >
                            {@render content()}
                        </TooltipTrigger>
                        <TooltipContent>{component.tooltip}</TooltipContent>
                    </Tooltip>
                {:else if href}
                    <EntryLink url={href} {newTab}>{@render content()}</EntryLink>
                {:else}
                    {@render content()}
                {/if}
            </Peek>
        </EntryRow>
        {#if component.helperText}<FieldDescription>{component.helperText}</FieldDescription>{/if}
    </div>
</Field>
