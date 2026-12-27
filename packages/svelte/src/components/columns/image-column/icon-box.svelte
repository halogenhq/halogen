<script lang="ts">
    import type { LucideIcon } from '@lucide/svelte';
    import { cn } from '@/lib/cn';

    // Stands where an image would.
    let {
        icon: Icon,
        text,
        circular,
        style,
    }: { icon: LucideIcon; text: string; circular?: boolean; style: string } = $props();
</script>

<span
    {style}
    class={cn(
        'inline-flex shrink-0 items-center justify-center bg-muted align-middle text-muted-foreground',
        circular ? 'rounded-full' : 'rounded-sm',
    )}
>
    <Icon aria-hidden="true" class="size-4" />
    <span class="sr-only">{text}</span>
</span>
