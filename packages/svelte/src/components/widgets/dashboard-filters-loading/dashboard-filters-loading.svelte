<script lang="ts">
    import { shownComponents, shownFields, type Form, type FormValues } from '@halogenhq/core';
    import { LabelledPlaceholder } from '@/components/form/field-placeholder';
    import { Field } from '@/components/ui/field';
    import { Skeleton } from '@/components/ui/skeleton';
    import { useTranslator } from '@/lib/i18n';
    import { applied, FILTERS_ROW } from './filters-row';

    // Each filter's label in its control's place, then the buttons' places, so that the widgets under the row stay where
    // they are as the filters take it.
    let { filters, values }: { filters: Form; values: FormValues } = $props();

    const t = useTranslator();
    const fields = $derived(
        shownFields(shownComponents(filters.components, 'create')).filter((field) => field.component !== 'Hidden'),
    );
    const buttons = $derived.by(() => {
        const labels = [t('widgets.filters.apply')];
        if (Object.keys(applied(values)).length > 0) labels.push(t('widgets.filters.reset'));
        return labels;
    });
</script>

<div class={FILTERS_ROW} role="status" aria-label={t('widgets.loading', { heading: t('widgets.filters.label') })}>
    <div class={FILTERS_ROW}>
        {#each fields as field (field.name)}
            <Field><LabelledPlaceholder label={field.label} /></Field>
        {/each}
    </div>
    <div class="flex flex-none gap-2">
        {#each buttons as label (label)}
            <Skeleton class="h-8 border border-transparent px-2.5 text-sm font-medium">
                <span class="invisible">{label}</span>
            </Skeleton>
        {/each}
    </div>
</div>
