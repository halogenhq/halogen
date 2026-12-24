<script lang="ts">
    import FileIcon from '@lucide/svelte/icons/file';
    import { cn } from '@/lib/cn';

    let { preview, class: className }: { preview?: string; class?: string } = $props();
</script>

{#if preview}
    <img src={preview} alt="" class={cn('size-10 shrink-0 rounded object-cover', className)} />
{:else}
    <span class={cn('flex size-10 shrink-0 items-center justify-center rounded bg-muted', className)}>
        <FileIcon aria-hidden="true" class="size-4 text-muted-foreground" />
    </span>
{/if}
