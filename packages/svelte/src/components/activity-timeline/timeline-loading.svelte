<script lang="ts">
    import { Skeleton } from '@/components/ui/skeleton';
</script>

<div aria-busy="true" class="flex flex-col gap-3 py-3">
    {#each { length: 2 }}
        <div class="flex gap-3">
            <Skeleton class="size-8 rounded-full" />
            <div class="flex flex-1 flex-col gap-2">
                <Skeleton class="h-4 w-1/2" />
                <Skeleton class="h-3 w-1/4" />
            </div>
        </div>
    {/each}
</div>
