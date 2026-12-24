<script lang="ts">
    import { RenderHook, useRenderHook } from '@/components/render-hook';
    import { DropdownMenuGroup, DropdownMenuSeparator } from '@/components/ui/dropdown-menu';

    let { hook }: { hook: 'userMenuItemsBefore' | 'userMenuItemsAfter' } = $props();
    const items = useRenderHook(() => hook);
</script>

{#if items.current.length > 0}
    <DropdownMenuGroup><RenderHook {hook} /></DropdownMenuGroup>
    <DropdownMenuSeparator />
{/if}
