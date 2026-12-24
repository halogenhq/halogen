<script lang="ts">
    import ShortcutSheet from '@/components/shell/shortcut-sheet/shortcut-sheet.svelte';
    import { SidebarProvider } from '@/components/ui/sidebar';
    import Run from '@/test/run.svelte';

    let { use, open = $bindable(false) }: { use: () => void; open?: boolean } = $props();
</script>

<SidebarProvider>
    <Run {use} />
    <ShortcutSheet bind:open />
</SidebarProvider>
