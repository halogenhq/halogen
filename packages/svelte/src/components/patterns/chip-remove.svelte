<script lang="ts">
    import XIcon from '@lucide/svelte/icons/x';
    import { ComboboxChipRemove } from '@ui-sdk/svelte/combobox';
    import { Button } from '@/components/patterns/button';

    // The button that removes a combobox's chip, named for the chip in the panel's language, in place of the registry
    // chip's own (`showRemove={false}`), whose name is English.
    let { label }: { label: string } = $props();
</script>

<ComboboxChipRemove class="-ms-1 opacity-50 hover:opacity-100" aria-label={label}>
    {#snippet render({ props })}
        <Button variant="ghost" size="icon-xs" {...props}>
            <XIcon aria-hidden="true" class="pointer-events-none" />
        </Button>
    {/snippet}
</ComboboxChipRemove>
