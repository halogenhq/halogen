<script lang="ts">
    import { listData } from '@halogenhq/core/choices';
    import { ChosenValue, SelectOptions, Trigger, type ListProps } from '@/components/fields/select-parts';
    import { Select, SelectContent } from '@/components/ui/select';

    let { choice, value, onChange, onBlur }: ListProps = $props();

    // A multiple select offers no more options once it holds `maxItems`.
    const isDisabled = (key: string) =>
        choice.disabledOptions.includes(key) ||
        (choice.maxItems !== null && value.length >= choice.maxItems && !value.includes(key));
</script>

<Select
    multiple
    virtualFocus
    name={choice.name}
    items={listData(choice, isDisabled)}
    itemToLabel={choice.label}
    placeholder={choice.placeholder}
    required={choice.required}
    disabled={choice.disabled}
    readOnly={choice.readOnly}
    bind:value={() => value, (keys) => onChange(keys ?? [])}
>
    <Trigger {choice} {onBlur}><ChosenValue {choice} /></Trigger>
    <SelectContent side={choice.side} alignItemWithTrigger={choice.side === undefined}>
        <SelectOptions {choice} {isDisabled} />
    </SelectContent>
</Select>
