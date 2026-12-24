<script lang="ts">
    import { SelectValue } from '@/components/ui/select';
    import type { Choice } from './choice';

    let { choice }: { choice: Choice } = $props();
</script>

<SelectValue class="min-w-0">
    {#snippet children(state)}
        <span class="truncate">{state.placeholder ? choice.placeholder : state.label}</span>
    {/snippet}
</SelectValue>
