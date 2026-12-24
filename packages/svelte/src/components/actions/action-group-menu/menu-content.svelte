<script lang="ts">
    import type { ActionGroup, DropdownPlacement } from '@halogenhq/core';
    import type { ComponentProps } from 'svelte';
    import { DropdownMenuContent } from '@/components/ui/dropdown-menu';

    let {
        group,
        ...props
    }: { group: ActionGroup } & Pick<ComponentProps<typeof DropdownMenuContent>, 'children' | 'container'> = $props();

    function position(placement: DropdownPlacement | null | undefined) {
        const [side, align = 'center'] = (placement ?? 'bottom-end').split('-') as [
            'top' | 'bottom' | 'left' | 'right',
            'start' | 'end' | 'center' | undefined,
        ];
        return { side, align };
    }
</script>

<!-- As wide as its longest label, rather than as its trigger, and aligned at the start, whatever the place it opens from
aligns, so its sections' labels line up with their items. -->
<DropdownMenuContent
    {...position(group.dropdownPlacement)}
    class="w-max! max-w-(--available-width) text-start"
    style={group.maxHeight ? `max-height: min(${group.maxHeight}px, var(--available-height))` : undefined}
    {...props}
/>
