<script lang="ts">
    import type { Snippet } from 'svelte';
    import { RenderHook } from '@/components/render-hook';
    import GuardedPart from './guarded-part.svelte';

    let { actions, resetKey }: { actions?: Snippet; resetKey: string } = $props();
</script>

<!-- A space between them would keep the `empty:` of what holds them from matching. -->
<RenderHook hook="pageHeaderActionsBefore" />{#if actions}<GuardedPart part={actions} {resetKey} />{/if}<RenderHook
    hook="pageHeaderActionsAfter"
/>
