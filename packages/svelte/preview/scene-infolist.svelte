<script lang="ts">
    import type { InfolistScene } from '@halogenhq/conformance/scene';
    import type { ActionView, EntryAction } from '@halogenhq/core';
    import { ActionTrigger } from '@/components/actions/action-trigger';
    import InfolistRenderer from '@/components/infolist-renderer.svelte';

    let { scene }: { scene: InfolistScene } = $props();
</script>

<!-- As the View page draws an entry's or a section's action, with no server to run it on. -->
{#snippet trigger({ action, state }: EntryAction, view: ActionView)}
    {#if state}<ActionTrigger {action} {state} {view} running={false} onRun={() => {}} />{/if}
{/snippet}

{#snippet suffixAction(entry: EntryAction)}
    {@render trigger(entry, entry.action.icon ? 'iconButton' : 'link')}
{/snippet}

{#snippet headerAction(entry: EntryAction)}{@render trigger(entry, 'button')}{/snippet}

<InfolistRenderer
    infolist={scene.infolist}
    record={scene.record}
    entryUrls={scene.props?.entryUrls ?? {}}
    {suffixAction}
    {headerAction}
/>
