<script lang="ts">
    import type { SelectChoice } from '@halogenhq/core/choices';
    import { SelectValue } from '@/components/ui/select';

    let { choice }: { choice: SelectChoice } = $props();
</script>

<SelectValue class="min-w-0">
    {#snippet children(state)}
        <span class="truncate">{state.placeholder ? choice.placeholder : state.label}</span>
    {/snippet}
</SelectValue>
