<script lang="ts">
    import type { ActionGroup } from '@halogenhq/core';
    import { menuPlacement } from '@halogenhq/core/action-items';
    import type { ComponentProps } from 'svelte';
    import { DropdownMenuContent } from '@/components/ui/dropdown-menu';

    let {
        group,
        ...props
    }: { group: ActionGroup } & Pick<ComponentProps<typeof DropdownMenuContent>, 'children' | 'container'> = $props();
</script>

<!-- As wide as its longest label, rather than as its trigger, and aligned at the start, whatever the place it opens from
aligns, so its sections' labels line up with their items. -->
<DropdownMenuContent
    {...menuPlacement(group.dropdownPlacement)}
    class="w-max! max-w-(--available-width) text-start"
    style={group.maxHeight ? `max-height: min(${group.maxHeight}px, var(--available-height))` : undefined}
    {...props}
/>
