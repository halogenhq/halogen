<script lang="ts">
    import { listData } from '@halogenhq/core/choices';
    import { Options, SearchInput, useSelectedLabel, type SingleProps } from '@/components/fields/select-parts';
    import { Combobox, useComboboxAnchor } from '@/components/ui/combobox';
    import { useListAnnouncement } from '@/lib/use-list-announcement.svelte';

    let { choice, value, onChange, onBlur }: SingleProps = $props();
    const announcement = useListAnnouncement();
    const anchor = useComboboxAnchor();
    let input = $state<HTMLInputElement | null>(null);
    const selected = useSelectedLabel(() => input);
    const isDisabled = (key: string) => choice.disabledOptions.includes(key);
</script>

<Combobox
    {announcement}
    items={listData(choice, isDisabled)}
    itemToLabel={choice.label}
    name={choice.name}
    required={choice.required}
    disabled={choice.disabled}
    readOnly={choice.readOnly}
    bind:value={() => value, (key) => onChange(key ?? null)}
    {...selected}
>
    <SearchInput {...anchor.props} bind:input {choice} {onBlur} />
    <Options {choice} options={choice.options} {isDisabled} anchor={anchor.current} />
</Combobox>
