<script lang="ts">
    import type { FilterOption } from '@halogenhq/core/filters';
    import type { ComponentProps } from 'svelte';
    import { CHECKBOX_ITEM, CheckboxMark } from '@/components/filters/filter-select';
    import { ComboboxItem } from '@/components/ui/combobox';
    import { cn } from '@/lib/cn';

    let {
        choice,
        multiple,
        index,
        ...props
    }: Omit<ComponentProps<typeof ComboboxItem>, 'value' | 'label' | 'children' | 'class'> & {
        choice: FilterOption;
        multiple: boolean;
        // Its place among the rows of a virtualized list.
        index?: number;
    } = $props();
</script>

<ComboboxItem
    class={cn(multiple && CHECKBOX_ITEM, index !== undefined && 'absolute inset-x-0 h-8')}
    value={choice.value}
    label={choice.label}
    {index}
    {...props}
>
    {#if multiple}
        <CheckboxMark />
    {/if}
    <span class="truncate">{choice.label}</span>
</ComboboxItem>
