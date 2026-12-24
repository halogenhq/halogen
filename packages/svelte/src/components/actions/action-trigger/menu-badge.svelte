<script lang="ts">
    import type { NavigationBadge } from '@halogenhq/core';
    import StatusBadge from '@/components/patterns/status-badge.svelte';

    let { badge }: { badge: NavigationBadge } = $props();
</script>

<StatusBadge color={badge.color ?? 'primary'} class="ms-auto">{badge.label}</StatusBadge>
