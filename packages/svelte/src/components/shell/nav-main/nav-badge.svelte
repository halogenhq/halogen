<script lang="ts">
    import type { NavigationBadge } from '@halogenhq/core';
    import { cn } from '@/lib/cn';
    import BadgeLabel from './badge-label.svelte';
    import { countTone } from './count-tone';

    // A navigation item's count outside the sidebar's own badge: in a menu, the top navigation or a sub-navigation.
    let { badge, id }: { badge: NavigationBadge; id?: string } = $props();
</script>

<span {id} class={cn('text-xs font-medium tabular-nums', countTone(badge, 'text-muted-foreground'))}>
    <BadgeLabel {badge} />
</span>
