<script lang="ts">
    import type { Color } from '@halogenhq/core';
    import { ProgressIndicator, ProgressTrack } from '@/components/ui/progress';
    import { barStyle } from './bar-style';

    // The bar alone, inside a progress that names it.
    let { color, class: className }: { color?: Color; class?: string } = $props();
</script>

<ProgressTrack class={className} style={barStyle(color)}><ProgressIndicator /></ProgressTrack>
