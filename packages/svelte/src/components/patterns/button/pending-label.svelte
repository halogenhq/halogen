<script lang="ts">
    import type { Snippet } from 'svelte';
    import Spinner from '@/components/patterns/spinner.svelte';
    import { cn } from '@/lib/cn';

    // The label stays in place under the spinner, unseen, so the button keeps its width and its accessible name.
    let { pending, children }: { pending: boolean; children?: Snippet } = $props();
</script>

{#if pending}<Spinner class="absolute inset-0 m-auto" />{/if}
<span class={cn('inline-flex items-center gap-[inherit]', pending && 'opacity-0')}>{@render children?.()}</span>
