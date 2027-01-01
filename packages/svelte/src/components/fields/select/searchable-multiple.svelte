<script lang="ts">
    import { listData } from '@halogenhq/core/choices';
    import { Chips, Options, type ListProps } from '@/components/fields/select-parts';
    import { Combobox, useComboboxAnchor } from '@/components/ui/combobox';
    import { useListAnnouncement } from '@/lib/use-list-announcement.svelte';

    let { choice, value, onChange, onBlur }: ListProps = $props();
    const announcement = useListAnnouncement();
    const anchor = useComboboxAnchor();
    const isDisabled = (key: string) => choice.disabledOptions.includes(key);
</script>

<Combobox
    multiple
    {announcement}
    items={listData(choice, isDisabled)}
    itemToLabel={choice.label}
    maxSelected={choice.maxItems ?? undefined}
    name={choice.name}
    required={choice.required}
    disabled={choice.disabled}
    readOnly={choice.readOnly}
    bind:value={() => value, (keys) => onChange(keys ?? [])}
>
    <Chips {...anchor.props} {choice} label={choice.label} onReorder={onChange} {onBlur} />
    <Options {choice} options={choice.options} {isDisabled} anchor={anchor.current} />
</Combobox>
