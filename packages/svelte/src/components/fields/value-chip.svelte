<script lang="ts">
    import ArrowLeftIcon from '@lucide/svelte/icons/arrow-left';
    import ArrowRightIcon from '@lucide/svelte/icons/arrow-right';
    import type { Snippet } from 'svelte';
    import { SortableHandle, SortableItem } from '@/components/fields/sortable';
    import ChipRemove from '@/components/patterns/chip-remove.svelte';
    import { ComboboxChip } from '@/components/ui/combobox';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import ItemButton from './item-button.svelte';

    let {
        value,
        chosen,
        name,
        removeLabel,
        buttons = false,
        instructions,
        class: className,
        onReorder,
        children,
    }: {
        value: string;
        // Every chip's value, in order.
        chosen: string[];
        name: string;
        removeLabel?: string;
        buttons?: boolean;
        // Those of the list's handles, in a list that reorders.
        instructions?: string;
        class?: string;
        onReorder?: (keys: string[]) => void;
        children: Snippet;
    } = $props();
    const t = useTranslator();

    function move(by: number) {
        const next = chosen.filter((other) => other !== value);
        next.splice(chosen.indexOf(value) + by, 0, value);
        onReorder?.(next);
    }
</script>

{#snippet sortable({ props, children, state }: { props: object; children?: Snippet<[any]>; state: unknown })}
    <SortableItem {...props} {value}>{@render children?.(state)}</SortableItem>
{/snippet}

<ComboboxChip
    {value}
    showRemove={false}
    class={cn('max-w-full min-w-0', className, instructions && 'ps-0')}
    render={instructions ? sortable : undefined}
>
    {#if instructions}<SortableHandle {value} label={name} {instructions} size="xs" />{/if}
    <span class="min-w-0 truncate"><bdi>{@render children()}</bdi></span>
    {#if instructions && buttons}
        <ItemButton
            size="icon-xs"
            label={t('forms.fields.chips.move_back', { label: name })}
            disabled={chosen[0] === value}
            onclick={() => move(-1)}
        >
            <ArrowLeftIcon aria-hidden="true" class="rtl:rotate-180" />
        </ItemButton>
        <ItemButton
            size="icon-xs"
            label={t('forms.fields.chips.move_forward', { label: name })}
            disabled={chosen.at(-1) === value}
            onclick={() => move(1)}
        >
            <ArrowRightIcon aria-hidden="true" class="rtl:rotate-180" />
        </ItemButton>
    {/if}
    {#if removeLabel}<ChipRemove label={removeLabel} />{/if}
</ComboboxChip>
