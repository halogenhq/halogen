<script lang="ts">
    import { modalWidth, type SelectOption, type SelectTable } from '@halogenhq/core';
    import type { ListParams } from '@halogenhq/core/table';
    import { untrack } from 'svelte';
    import type { Related } from '@/components/fields/select-relationship';
    import { Button } from '@/components/patterns/button';
    import { DIALOG_BODY, ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
    import { DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
    import { Skeleton } from '@/components/ui/skeleton';
    import { body } from '@/lib/body';
    import { getJson } from '@/lib/http.svelte';
    import { useTranslator } from '@/lib/i18n';
    import TableSelectChoices from './table-select-choices.svelte';

    // The table of the related resource over the records that the select offers, whose search, sort, filters, tab and
    // page stay in the modal, so the page and its form keep theirs. The choices stay too as the table moves on.
    let {
        url,
        params,
        title,
        chosen,
        multiple,
        maxItems,
        disabledOptions,
        onChoose,
        onClosed,
    }: {
        // The select's endpoint, whose query string takes the table's state, as a list's does.
        url: string;
        params: Related['params'];
        title: string;
        chosen: SelectOption[];
        multiple: boolean;
        // What a multiple select holds at most.
        maxItems: number | null;
        // They show but can't be chosen.
        disabledOptions: string[];
        onChoose: (options: SelectOption[]) => void;
        // Once the modal's closing animation has ended.
        onClosed: () => void;
    } = $props();
    const t = useTranslator();
    const id = $props.id();
    let open = $state(true);
    let choices = $state.raw(untrack(() => chosen));

    // The table stays as it is while the next page of it loads, and after one that failed to.
    let query = $state.raw<ListParams>({});
    let table = $state.raw<SelectTable>();
    let status = $state<'loading' | 'loaded' | 'failed'>('loading');
    const sent = $derived(JSON.stringify({ ...query, ...params }));
    $effect(() => {
        const controller = new AbortController();
        status = 'loading';
        getJson<SelectTable>(url, {
            params: JSON.parse(sent) as Record<string, unknown>,
            signal: controller.signal,
        }).then(
            (answer) => {
                table = answer;
                status = 'loaded';
            },
            () => {
                if (!controller.signal.aborted) status = 'failed';
            },
        );
        return () => controller.abort();
    });

    function select(options: SelectOption[], selected: boolean) {
        const keys = options.map((option) => option.value);
        if (!selected) choices = choices.filter((choice) => !keys.includes(choice.value));
        else if (!multiple) choices = options.slice(-1);
        else {
            const added = options.filter((option) => !choices.some(({ value }) => value === option.value));
            choices = [...choices, ...added].slice(0, maxItems ?? undefined);
        }
    }

    const summary = $derived.by(() => {
        if (!multiple) return choices[0]?.label;
        const count = choices.length;
        return maxItems === null
            ? t('table.selection.count', { count })
            : t('forms.fields.select.table_count', { count, max: maxItems });
    });

    function choose() {
        onChoose(choices);
        open = false;
    }
</script>

<!-- A dialog renders in place, so the page's form would hold the table's inputs: the body holds it instead. -->
<ResponsiveDialog bind:open container={body} onOpenChangeComplete={(next) => next || onClosed()}>
    <ResponsiveDialogContent class={modalWidth(null, '5xl')} initialFocus={() => document.getElementById(id)}>
        <DialogHeader class="pe-8">
            <DialogTitle {id} tabindex={-1} class="outline-none">{title}</DialogTitle>
        </DialogHeader>
        <div class={DIALOG_BODY}>
            {#if table}
                <TableSelectChoices
                    {table}
                    loading={status === 'loading'}
                    {choices}
                    {multiple}
                    {disabledOptions}
                    onVisit={(next) => (query = next)}
                    onChoose={select}
                />
            {/if}
            {#if status === 'failed'}
                <p role="alert" class="text-sm text-destructive">{t('forms.fields.select.table_failed')}</p>
            {:else if !table}
                <Skeleton class="h-96 w-full" />
            {/if}
        </div>
        <DialogFooter class="sm:items-center">
            <p role="status" class="min-w-0 truncate text-sm text-muted-foreground sm:me-auto">{summary}</p>
            <Button type="button" variant="outline" onclick={() => (open = false)}>{t('actions.cancel')}</Button>
            <Button type="button" onclick={choose}>{t('forms.fields.select.table_choose')}</Button>
        </DialogFooter>
    </ResponsiveDialogContent>
</ResponsiveDialog>
