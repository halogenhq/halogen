<script lang="ts">
    import GripVerticalIcon from '@lucide/svelte/icons/grip-vertical';
    import { Button } from '@/components/patterns/button';
    import { NameTip } from '@/components/patterns/tip';
    import { useTranslator } from '@/lib/i18n';
    import { parts } from './parts';

    // Named after the item's `label`.
    let {
        value,
        label,
        instructions,
        size = 'sm',
    }: {
        value: string;
        label: string;
        // The id of the list's `SortableInstructions`.
        instructions: string;
        // `xs` fits inside a chip.
        size?: 'xs' | 'sm';
    } = $props();
    const t = useTranslator();
</script>

<NameTip name={t('forms.fields.sortable.handle', { label })}>
    {#snippet render({ props })}
        <parts.Handle
            {...props}
            {value}
            {label}
            aria-describedby={instructions}
            class="cursor-grab touch-none active:cursor-grabbing"
        >
            {#snippet render(handle)}
                <Button {...handle.props} variant="ghost" size={`icon-${size}`}>
                    <GripVerticalIcon aria-hidden="true" />
                </Button>
            {/snippet}
        </parts.Handle>
    {/snippet}
</NameTip>
