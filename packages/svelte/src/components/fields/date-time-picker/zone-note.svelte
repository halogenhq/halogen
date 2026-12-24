<script lang="ts">
    import { Tip } from '@/components/patterns/tip';

    let { id, offset }: { id: string; offset: { name: string; offset: string } } = $props();
</script>

<Tip type="label" text={offset.name} class="shrink-0 text-sm whitespace-nowrap text-muted-foreground">
    {#snippet render({ props })}<span {...props} {id}>{offset.offset}</span>{/snippet}
</Tip>
