<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';

    const OptionFormDialog = lazyPart(() => import('@/components/fields/option-form.svelte'), 'OptionFormDialog');
    const TableSelectDialog = lazyPart(() => import('@/components/fields/table-select.svelte'), 'TableSelectDialog');
</script>

<script lang="ts">
    import type { SelectOption } from '@halogenhq/core';
    import Suspense from '@/components/suspense.svelte';
    import { useTranslator } from '@/lib/i18n';
    import type { Related } from './use-related-search.svelte';

    // The modals of a relationship select, which its buttons open: the related resource's form, which creates a record
    // named as the user typed or edits the chosen one, and the table that it chooses from.
    let {
        related,
        chosen,
        multiple,
        maxItems,
        disabledOptions,
        onSaved,
        onChoose,
    }: {
        related: Pick<Related, 'optionForm' | 'table' | 'params'>;
        chosen: SelectOption[];
        multiple: boolean;
        // What a multiple select holds at most.
        maxItems: number | null;
        // They show but can't be chosen.
        disabledOptions: string[];
        onSaved: (option: SelectOption) => void;
        onChoose: (options: SelectOption[]) => void;
    } = $props();
    const t = useTranslator();

    let form = $state.raw<{ url: string; title: string; draft?: Record<string, string> }>();
    let choosing = $state(false);

    export function create(query: string) {
        const { url, query: type, label, titleAttribute } = related.optionForm;
        form = {
            url: `${url}${type}`,
            title: t('forms.fields.select.create_option', { label }),
            draft: titleAttribute ? { [titleAttribute]: query } : undefined,
        };
    }

    export function edit(key: string) {
        const { url, query: type, label } = related.optionForm;
        form = {
            url: `${url}/${encodeURIComponent(key)}${type}`,
            title: t('forms.fields.select.edit_option', { label }),
        };
    }

    export function choose() {
        choosing = true;
    }
</script>

{#if form}
    <Suspense><OptionFormDialog {...form} {onSaved} onClosed={() => (form = undefined)} /></Suspense>
{/if}
{#if choosing}
    <Suspense>
        <TableSelectDialog
            url={related.table.url}
            params={related.params}
            title={t('forms.fields.select.table_open', { label: related.table.label })}
            {chosen}
            {multiple}
            {maxItems}
            {disabledOptions}
            {onChoose}
            onClosed={() => (choosing = false)}
        />
    </Suspense>
{/if}
