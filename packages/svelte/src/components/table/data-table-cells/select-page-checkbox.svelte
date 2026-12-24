<script lang="ts">
    import CheckIcon from '@lucide/svelte/icons/check';
    import MinusIcon from '@lucide/svelte/icons/minus';
    import { Checkbox, CheckboxIndicator } from '@ui-sdk/svelte/checkbox';
    import { useTranslator } from '@/lib/i18n';
    import { useRows } from './context';

    // The registry's checkbox draws a partial selection as its check on no fill, which reads as a disabled checked box, so
    // the page's checkbox takes UI SDK's parts in the registry's look, filled with a dash while some rows are selected.
    const rows = useRows();
    const t = useTranslator();

    const classes = [
        'relative flex size-4 shrink-0 items-center justify-center rounded-[4px] border border-input transition-colors outline-none after:absolute after:-inset-x-3 after:-inset-y-2 focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50',
        'data-checked:border-primary data-checked:bg-primary data-checked:text-primary-foreground data-indeterminate:border-primary data-indeterminate:bg-primary data-indeterminate:text-primary-foreground dark:data-checked:bg-primary dark:data-indeterminate:bg-primary',
    ];
</script>

{#if rows.choosesOne}
    <span class="sr-only">{t('table.selection.select_row')}</span>
{:else}
    <Checkbox
        class={classes}
        data-select-page=""
        aria-label={t('table.selection.select_page')}
        checked={rows.selected.page === 'some' ? 'indeterminate' : rows.selected.page === 'all'}
        onCheckedChange={(next) => rows.selection.togglePage(next === true)}
    >
        <CheckboxIndicator class="grid place-content-center text-current">
            {#if rows.selected.page === 'some'}
                <MinusIcon class="size-3.5" aria-hidden="true" />
            {:else}
                <CheckIcon class="size-3.5" aria-hidden="true" />
            {/if}
        </CheckboxIndicator>
    </Checkbox>
{/if}
