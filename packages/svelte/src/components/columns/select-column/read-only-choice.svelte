<script lang="ts">
    import type { Color } from '@halogenhq/core';
    import Swatch from './swatch.svelte';

    // A cell that the user can't change reads as its choice, not as a select that does nothing.
    let { label, swatch }: { label: string; swatch: Color | undefined } = $props();
</script>

<span class="flex min-w-0 items-center gap-1.5"><Swatch color={swatch} /><span class="truncate">{label}</span></span>
