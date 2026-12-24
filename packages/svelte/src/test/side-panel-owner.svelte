<script lang="ts">
    import { useHeldSidePanel, useSidePanel } from '@/components/patterns/side-panel';
    import Portal from '@/components/portal.svelte';

    // An owner with its own state, which the panel keeps as it draws the owner's content.
    let { title }: { title: string } = $props();
    // svelte-ignore state_referenced_locally
    const side = useSidePanel(title.toLowerCase(), () => ({ title, isSheet: title === 'Notes' }));
    const { hold, release } = useHeldSidePanel();
    let count = $state(0);
</script>

<button type="button" onclick={side.open}>Open {title}</button>
<Portal to={side.target}>
    <button type="button" onclick={() => count++}>{title} counted {count}</button>
    <button type="button" onclick={hold}>Save {title}</button>
    <button type="button" onclick={release}>Saved {title}</button>
</Portal>

<Portal to={side.tools}><button type="button" onclick={() => (count = 0)}>Reset {title}</button></Portal>
