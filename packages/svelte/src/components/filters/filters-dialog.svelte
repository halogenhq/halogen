<script lang="ts">
    import { modalWidth } from '@halogenhq/core';
    import { defersFilters } from '@halogenhq/core/filters';
    import XIcon from '@lucide/svelte/icons/x';
    import FiltersHeading from '@/components/filters/filters-heading.svelte';
    import { FiltersForm, type FiltersProps } from '@/components/filters/table-filters';
    import { Button } from '@/components/patterns/button';
    import { FilterButton } from '@/components/patterns/filter-button';
    import { DIALOG_BODY, ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
    import { DialogClose, DialogTitle } from '@/components/ui/dialog';
    import { useTranslator } from '@/lib/i18n';

    // On a phone the filters open in a bottom sheet whatever the layout.
    let { table, values, labels, forms, optionsUrl, onApply, onReset }: FiltersProps = $props();

    const t = useTranslator();
    let open = $state(false);
</script>

<ResponsiveDialog bind:open>
    <FilterButton count={Object.keys(values).length} aria-haspopup="dialog" onclick={() => (open = true)} />
    <ResponsiveDialogContent class={modalWidth(table.filtersFormWidth, 'lg')} showCloseButton={false}>
        <FiltersHeading {values} {onReset}>
            <DialogTitle>{t('table.filters.label')}</DialogTitle>
            {#snippet close()}
                <DialogClose aria-label={t('layout.close')}>
                    {#snippet render({ props, state, children })}
                        <Button class="-me-1" variant="ghost" size="icon-sm" {...props}>
                            {@render children?.(state)}
                        </Button>
                    {/snippet}
                    <XIcon aria-hidden="true" />
                </DialogClose>
            {/snippet}
        </FiltersHeading>
        <FiltersForm
            {table}
            {values}
            {labels}
            {forms}
            {optionsUrl}
            deferred={defersFilters(table, 'modal')}
            body={DIALOG_BODY}
            {onApply}
            onApplied={() => (open = false)}
        />
    </ResponsiveDialogContent>
</ResponsiveDialog>
