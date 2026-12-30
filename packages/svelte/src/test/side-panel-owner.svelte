<script lang="ts">
    import { useHeldSidePanel, useSidePanel } from '@/components/patterns/side-panel';
    import Portal from '@/components/portal.svelte';

    let { title }: { title: string } = $props();
    // svelte-ignore state_referenced_locally
    const side = useSidePanel(title.toLowerCase(), () => ({ title, isSheet: title === 'Notes' }));
    const { hold, release } = useHeldSidePanel();
</script>

<button type="button" onclick={side.open}>Open {title}</button>
<Portal to={side.target}>
    <button type="button" onclick={hold}>Save {title}</button>
    <button type="button" onclick={release}>Saved {title}</button>
</Portal>
