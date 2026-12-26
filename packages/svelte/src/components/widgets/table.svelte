<script lang="ts">
    import { recordUrl, type ResourceRecord, type TableWidgetData } from '@halogenhq/core';
    import { usePage } from '@inertiajs/svelte';
    import { ActionRunnerModal, useActionRunner } from '@/components/actions/action-runner';
    import { RenderHook } from '@/components/render-hook';
    import DataTable from '@/components/table/data-table.svelte';

    // The table's state lives under the widget's `name` in the page's query string, as `latest-posts[page]=2`, and its
    // visits reload the widget's prop alone.
    let {
        data,
        name,
        prop,
        heading,
        description,
    }: {
        data: TableWidgetData;
        name: string;
        prop: string;
        // In the place of the table's own.
        heading?: string | null;
        description?: string | null;
    } = $props();

    const page = usePage();
    const resource = $derived(
        heading
            ? {
                  ...data.resource,
                  table: { ...data.resource.table, heading, description: description ?? undefined },
              }
            : data.resource,
    );
    const base = $derived(`${page.props.panel.path}/${resource.slug}`);
    // The record actions run under the resource's URL, as they would on its list, and open their modals here. A run reloads
    // the widget and the navigation's badges alone, rather than every widget.
    const runner = useActionRunner(() => ({
        slug: resource.slug,
        resourceUrl: base,
        defaults: { only: [prop, 'navigationBadges'] },
    }));
    const embedded = $derived({
        namespace: name,
        prop,
        isCard: true,
        withoutPagination: !data.paginated,
        rows: 'page' as const,
        recordUrl: (record: ResourceRecord) => recordUrl(base, resource, record),
        runnerFor: () => runner,
        url: base,
        runner,
    });
</script>

<div class="flex flex-col gap-3 md:gap-5">
    <RenderHook hook="tableWidgetStart" />
    <DataTable
        {resource}
        records={data.records}
        can={data.can}
        recordActions={data.recordActions}
        recordUrls={data.recordUrls}
        query={data.query}
        summaries={data.summaries}
        {embedded}
    />
    <RenderHook hook="tableWidgetEnd" />
    <ActionRunnerModal {runner} />
</div>
