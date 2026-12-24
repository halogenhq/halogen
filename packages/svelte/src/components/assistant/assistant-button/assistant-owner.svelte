<script lang="ts">
    import { usePanel } from '@/lib/panel-context.svelte';
    import AssistantPlace from './assistant-place.svelte';
    import { keysOf } from './owners';

    // The assistant's place in the persistent layout, its shortcut and what the page offers to share. A panel without an
    // assistant, or a user who may not open it, has none of them.
    const panel = usePanel();
    const assistant = $derived(panel.current.assistant);
</script>

{#if assistant}
    <AssistantPlace keys={keysOf(assistant)} description={assistant.description} />
{/if}
