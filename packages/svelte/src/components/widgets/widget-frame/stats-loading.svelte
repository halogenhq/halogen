<script lang="ts">
    import { trim } from '@halogenhq/core';
    import { Skeleton } from '@/components/ui/skeleton';
    import { useTranslator } from '@/lib/i18n';
    import StatsCard from './stats-card.svelte';

    // As high as a row of figures with a line under each, since only the data says how many there are.
    let { heading, ...header }: { heading?: string | null; headingAs?: 'h2' | 'h5'; description?: string | null } =
        $props();
    const t = useTranslator();
</script>

<div class="@container" role="status" aria-label={trim(t('widgets.loading', { heading: heading ?? '' }))}>
    <StatsCard {heading} {...header}>
        <Skeleton class="mx-4 mt-3 mb-4 h-20 @2xl:h-21" />
    </StatsCard>
</div>
