<script lang="ts">
    import { AppSidebar } from '@/components/shell/app-sidebar';
    import { useShellSidebar } from '@/lib/use-shell-sidebar.svelte';

    // With the navigation in the topbar, the sidebar opens over the page below its breakpoint alone.
    const shell = useShellSidebar();
</script>

{#if shell.overPage}<AppSidebar />{/if}
