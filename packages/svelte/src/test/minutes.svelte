<script lang="ts">
    import type { CustomColumnProps } from '@halogenhq/core';

    // A host's column.
    let { value }: CustomColumnProps<null, number> = $props();
</script>

<span>{value} min</span>
