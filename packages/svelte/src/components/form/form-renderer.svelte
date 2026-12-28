<script module lang="ts">
    import type { ResponsiveCount } from '@halogenhq/core';
    import type { FormFiles } from '@halogenhq/core/upload';

    // Those that a bare `columns(2)` gives a form, as many of two as keep 14rem each.
    const FORM_COLUMNS: ResponsiveCount = { default: 1, md: 2 };
</script>

<script lang="ts">
    import type { FormStore, OptionLabels } from '@halogenhq/core';
    import { gridColumns } from '@halogenhq/core/grid';
    import { setContext, untrack, type Snippet } from 'svelte';
    import { LABELS_INSIDE } from '@/components/fields/field-label';
    import { FORM_STORE } from '@/components/fields/form-actions';
    import { provideHostForm } from '@/lib/use-form-context';
    import { useFormSelector } from '@/lib/use-form-store.svelte';
    import { useKept } from '@/lib/use-kept.svelte';
    import { preload } from './form-chunks';
    import type { FormContext } from './form-field';
    import FormBody from './form-items/form-body.svelte';
    import FormContents from './form-items/form-contents.svelte';

    // A conditionally hidden field stays mounted, and is disabled, so that it keeps its value and the browser doesn't
    // validate it. A layout hides while its conditions hide it or every one of its components hides. Each part follows
    // what it shows of the store alone, so a change draws the fields it reaches and nothing around them.
    let {
        store: given,
        resourceUrl,
        optionsUrl,
        optionLabels = {},
        entryUrls = {},
        columns = FORM_COLUMNS,
        recordKey,
        files,
        tableOfContents,
        fillsPage,
        autofocus,
        labelLinks,
        row = false,
    }: {
        // One for the component's life.
        store: FormStore;
        // The rich editor loads its mentions and blocks under it.
        resourceUrl: string;
        // The selects whose options the server finds ask for them under it: an action's URL for its modal's, and
        // `resourceUrl` otherwise.
        optionsUrl?: string;
        // The records that the relationship fields have chosen, by field.
        optionLabels?: OptionLabels;
        // By the entry's name.
        entryUrls?: Record<string, string>;
        // `FORM_COLUMNS` for components without a form's schema, as an action's modal.
        columns?: ResponsiveCount;
        // A relationship select that ignores the record being edited leaves it out.
        recordKey?: string;
        // A form without it, such as a relation manager's, can't upload.
        files?: FormFiles;
        // Lists the form's sections above its components, with a link to each.
        tableOfContents?: boolean;
        // A page's form shows its components in cards: its sections are cards, and the components between them sit in a
        // card of their own.
        fillsPage?: boolean;
        // Focused in place of the schema's `autofocus` field, as the field the user was in before the bundle ran.
        autofocus?: string;
        // A link at the end of a field's label line, by the field's name. It follows the field in the tab order.
        labelLinks?: Record<string, Snippet>;
        // One row that wraps instead of the form's grid, each field as wide as its control, as a page header's filters.
        row?: boolean;
    } = $props();
    const store = untrack(() => given);

    const components = useFormSelector(store, (form) => form.components);
    const operation = useFormSelector(store, (form) => form.operation);
    const kept = useKept(() => ({
        resourceUrl,
        optionsUrl: optionsUrl ?? resourceUrl,
        optionLabels,
        entryUrls,
        columns: gridColumns(columns),
        recordKey,
        files,
    }));
    const context = $derived<FormContext>({ ...kept.current, store, operation: operation.current, labelLinks });

    $effect(() => void preload(components.current, operation.current));

    setContext(FORM_STORE, store);
    provideHostForm(store);
    setContext(
        LABELS_INSIDE,
        untrack(() => row),
    );
</script>

{#if tableOfContents}
    <div class="@container/form">
        <div class="flex flex-col gap-3 sm:gap-5">
            <FormContents {store} />
            <FormBody {context} {fillsPage} {autofocus} {row} />
        </div>
    </div>
{:else}
    <FormBody {context} {fillsPage} {autofocus} {row} />
{/if}
