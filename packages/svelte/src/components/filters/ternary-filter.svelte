<script lang="ts">
    import { ternaryOptions, type FilterOf } from '@halogenhq/core/filters';
    import { FilterSelect, type FilterProps, type FilterTrigger } from '@/components/filters/filter-select';
    import { useTranslator } from '@/lib/i18n';

    // `filter[name]` is `1` or `0`, or absent.
    let {
        filter,
        value,
        labels,
        labelId,
        popup,
        onChange,
        trigger,
    }: FilterProps<FilterOf<'TernaryFilter' | 'TrashedFilter'>> & { trigger?: FilterTrigger } = $props();

    const t = useTranslator();
    const options = $derived(ternaryOptions(filter, t));
</script>

<FilterSelect {filter} {value} {labels} {labelId} {popup} {options} {onChange} {trigger} />
