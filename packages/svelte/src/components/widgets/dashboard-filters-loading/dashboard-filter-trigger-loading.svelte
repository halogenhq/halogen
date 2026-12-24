<script lang="ts">
    import type { FormValues } from '@halogenhq/core';
    import { FilterButton } from '@/components/patterns/filter-button';
    import { applied } from './filters-row';

    let { values }: { values: FormValues } = $props();
</script>

<div class="flex min-w-0 flex-col gap-2">
    <FilterButton class="self-start" count={Object.keys(applied(values)).length} disabled />
</div>
