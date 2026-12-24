<script lang="ts">
    import type { SelectOption } from '@halogenhq/core';
    import { CHECKBOX_ITEM, CheckboxMark } from '@/components/filters/filter-select';
    import { Select, SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
    import { useTranslator } from '@/lib/i18n';

    let {
        options,
        value,
        onChange,
    }: { options: SelectOption[]; value: string[]; onChange: (value: string[]) => void } = $props();

    const t = useTranslator();
    const summary = $derived(
        value.length === 1
            ? (options.find((option) => option.value === value[0])?.label ?? value[0])
            : t('table.filters.selected', { count: value.length }),
    );
</script>

<Select multiple items={options} {value} onValueChange={onChange}>
    <SelectTrigger class="min-w-32 flex-1" aria-label={t('table.filters.query_builder.value')}>
        <SelectValue><span class="truncate">{summary}</span></SelectValue>
    </SelectTrigger>
    <SelectContent>
        <SelectGroup>
            {#each options as option (option.value)}
                <SelectItem class={CHECKBOX_ITEM} value={option.value}><CheckboxMark /> {option.label}</SelectItem>
            {/each}
        </SelectGroup>
    </SelectContent>
</Select>
