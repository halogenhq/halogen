<script module lang="ts">
    import type { Records } from '@halogenhq/core';
    import type { RunnerState } from '@/components/actions/action-runner';

    // In an answer narrower than this, whose panel the user sizes, a record is a line rather than a table's row.
    const TABLE_FROM = 480;

    const NO_RUNNER: RunnerState = { run: () => {}, running: null };

    const hasOnePage = (records: Records) => 'last_page' in records && records.last_page <= 1;
</script>

<script lang="ts">
    import { listUrl as listAddress, recordUrl, type ResourceRecord, type TableWidgetData } from '@halogenhq/core';
    import { tableRange } from '@halogenhq/core/screens';
    import type { ListParams } from '@halogenhq/core/table';
    import { Link } from '@inertiajs/svelte';
    import { Button } from '@/components/patterns/button';
    import type { EmbeddedTable } from '@/components/table/data-table-props';
    import DataTable from '@/components/table/data-table.svelte';
    import { useTranslator } from '@/lib/i18n';
    import { usePanel } from '@/lib/panel-context.svelte';

    // A screen's table pages, sorts, searches and filters in place, on no page's props, and its rows open their records.
    // Its actions stay on the list, which **Open the list** leads to with the same query.
    let {
        data,
        heading,
        listUrl,
        namespace,
        source,
        inAnswer,
    }: {
        data: TableWidgetData;
        heading?: string;
        // The resource's list with the table's query.
        listUrl?: string;
        namespace: string;
        source: { visit: (params: ListParams) => void; loading: boolean };
        // In an answer, whose panel leaves it its rows, its sort and its pages. The search, the filters, View and **Open
        // the list** are on the screen's page.
        inAnswer: boolean;
    } = $props();

    const t = useTranslator();
    const panel = usePanel();
    // The part's query names its tab, so the list's tabs, which would show All over a filtered part, stay on the list.
    const resource = $derived({
        ...data.resource,
        table: { ...data.resource.table, tabs: undefined, ...(heading ? { heading, description: undefined } : {}) },
    });
    let isNarrow = $state(true);
    function follow(element: HTMLElement) {
        const measure = () => (isNarrow = element.clientWidth < TABLE_FROM);
        measure();
        const observer = new ResizeObserver(measure);
        observer.observe(element);
        return () => observer.disconnect();
    }
    const base = $derived(`${panel.current.path}/${resource.slug}`);
    const embedded = $derived<EmbeddedTable>({
        namespace,
        prop: '',
        withoutPagination: !data.paginated || hasOnePage(data.records),
        withoutToolbar: inAnswer,
        isCard: !inAnswer,
        isOnCard: inAnswer,
        isNarrow: inAnswer && isNarrow,
        rows: 'page',
        recordUrl: (record: ResourceRecord) => recordUrl(base, resource, record),
        runnerFor: () => NO_RUNNER,
        url: listAddress(panel.current.path, resource),
        runner: NO_RUNNER,
        source,
        // An answer's parts sit under its screen's title, as the other parts' headings do.
        headingLevel: inAnswer ? 'h5' : 'h2',
    });
</script>

<!-- What an answer without a pager shows of its records is beside its heading. -->
{#snippet range()}
    <p class="shrink-0 text-sm text-muted-foreground tabular-nums">{tableRange(data, t)}</p>
{/snippet}

{#snippet openList()}
    <Button variant="ghost" size="sm" class="-my-1 -me-2.75">
        {#snippet render({ props, state, children })}
            <Link {...props} href={listUrl!}>{@render children?.(state)}</Link>
        {/snippet}
        {t('screens.open_list')}
    </Button>
{/snippet}

<div {@attach follow}>
    <DataTable
        {resource}
        records={data.records}
        can={data.can}
        recordUrls={data.recordUrls}
        query={data.query}
        summaries={data.summaries}
        {embedded}
        headingEnd={inAnswer
            ? resource.table.heading && !data.paginated
                ? range
                : undefined
            : listUrl
              ? openList
              : undefined}
    />
</div>
