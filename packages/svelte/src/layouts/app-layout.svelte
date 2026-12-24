<script lang="ts">
    import type { Snippet } from 'svelte';
    import { PageDockProvider } from '@/components/patterns/page-header';
    import PageShell from '@/components/shell/page/page-shell.svelte';
    import type { LayoutProps } from '@/types';

    let props: LayoutProps & { children: Snippet } = $props();
</script>

<PageDockProvider><PageShell {...props} /></PageDockProvider>
