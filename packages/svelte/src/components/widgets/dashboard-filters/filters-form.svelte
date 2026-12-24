<script lang="ts">
    import type { ResourceRecord } from '@halogenhq/core';
    import type { Snippet } from 'svelte';
    import FormRenderer from '@/components/form/form-renderer.svelte';
    import { FieldGroup } from '@/components/ui/field';
    import { applied, FILTERS_ROW } from '@/components/widgets/dashboard-filters-loading';
    import { useTranslator } from '@/lib/i18n';
    import { useFormStore } from '@/lib/use-form-store.svelte';
    import { visit, type DashboardFiltersProps } from './props';

    let {
        dashboard,
        values,
        errors,
        optionLabels,
        inline = false,
        onApplied,
        children,
    }: DashboardFiltersProps & { inline?: boolean; onApplied?: () => void; children: Snippet } = $props();

    const t = useTranslator();
    const form = $derived(dashboard.filters!);
    const store = useFormStore(() => ({
        components: form.components,
        operation: 'create',
        record: values as ResourceRecord,
        errors,
    }));

    function apply(event: SubmitEvent) {
        event.preventDefault();
        visit(dashboard, applied(store.getSnapshot().submitted));
        onApplied?.();
    }
</script>

<form class={inline ? FILTERS_ROW : undefined} aria-label={t('widgets.filters.label')} novalidate onsubmit={apply}>
    {#if inline}
        <FormRenderer {store} resourceUrl={dashboard.url} {optionLabels} columns={form.columns} row />
        <div class="flex flex-none gap-2">{@render children()}</div>
    {:else}
        <FieldGroup>
            <FormRenderer {store} resourceUrl={dashboard.url} {optionLabels} columns={form.columns} />
            {@render children()}
        </FieldGroup>
    {/if}
</form>
