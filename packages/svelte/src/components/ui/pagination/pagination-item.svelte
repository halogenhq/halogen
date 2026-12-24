<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';

    let { children, ...props }: SvelteHTMLElements['li'] = $props();
</script>

<li data-slot="pagination-item" {...props}>{@render children?.()}</li>
