<script lang="ts">
    import type { ComponentProps } from 'svelte';
    import { Dialog } from '@/components/ui/dialog';
    import { useIsBelow } from '@/lib/use-breakpoint.svelte';
    import { useCoversWindowBottom } from '@/lib/use-covers-window-bottom.svelte';

    // Decided each time it opens: a dialog centred in the window from `sm` up, and a bottom sheet below it.
    let { open = $bindable(), ...props }: Omit<ComponentProps<typeof Dialog>, 'presentation'> = $props();
    const sheet = useIsBelow(() => 'sm');
    useCoversWindowBottom(() => sheet.current && open === true);
</script>

<Dialog presentation={sheet.current ? 'sheet' : 'dialog'} bind:open {...props} />
