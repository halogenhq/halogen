<script lang="ts">
    import { setContext, type Snippet } from 'svelte';
    import { Place, SIDE_PANEL } from './context.svelte';

    // The place beside the page, at its end side, which the assistant and a record's discussion take one at a time. From
    // the sidebar's breakpoint up it docks, and the page, which follows its container, takes the rest of the width. The
    // page's element stays as it is as the panel opens and closes, so that nothing of the page mounts again. Below the
    // breakpoint it lies over the page, and closes as the page behind it changes: a non-modal sheet at the end edge, or
    // on a phone a modal one from the bottom, under the top bar's edge. It ends at the on-screen keyboard, which would
    // otherwise cover what the panel holds at its foot. The panel lives in the persistent layout, so a docked one stays
    // open from page to page while its owner does.
    let { children }: { children: Snippet } = $props();
    setContext(SIDE_PANEL, new Place());
</script>

{@render children()}
