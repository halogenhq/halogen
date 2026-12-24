<script lang="ts">
    import { useIsBelow } from '@/lib/use-breakpoint.svelte';
    import { useDock } from './context.svelte';

    // On a phone, the end of a form's bar takes the page's actions, folded into their menu.
    const dock = useDock();
    const isPhone = useIsBelow(() => 'sm');

    function hold(slot: HTMLElement) {
        dock!.slot = slot;
        return () => void (dock!.slot = null);
    }
</script>

{#if isPhone.current && dock}<div {@attach hold} class="flex empty:hidden"></div>{/if}
