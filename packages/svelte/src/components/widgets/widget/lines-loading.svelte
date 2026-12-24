<script lang="ts">
    import { Skeleton } from '@/components/ui/skeleton';

    let { label, heading }: { label: string; heading?: string | null } = $props();
</script>

<div class="flex flex-col gap-2" role="status" aria-label={label}>
    {#if heading}
        <h2 class="text-base font-medium">{heading}</h2>
    {:else}
        <Skeleton class="h-6 w-1/3" />
    {/if}
    <Skeleton class="h-48" />
</div>
