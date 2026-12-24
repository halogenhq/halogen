<script lang="ts">
    import type { Snippet } from 'svelte';
    import { Button } from '@/components/patterns/button';
    import { Badge } from '@/components/ui/badge';
    import { cn } from '@/lib/cn';

    // A passkey, a token or a client that the user may take back, whose button names it.
    let {
        class: className,
        icon,
        title,
        badge,
        lines,
        action,
        onAction,
    }: {
        class?: string;
        icon?: Snippet;
        title: string;
        badge?: string;
        lines: string[];
        action: string;
        onAction: () => void;
    } = $props();
</script>

<li class={cn('flex items-start gap-3', className)}>
    {#if icon}<span class="mt-0.5 text-muted-foreground" aria-hidden="true">{@render icon()}</span>{/if}
    <div class="flex min-w-0 flex-1 flex-col gap-0.5">
        <div class="flex flex-wrap items-center gap-2">
            <span class="min-w-0 text-sm wrap-anywhere font-medium">{title}</span>
            {#if badge}
                <Badge variant="outline" class="h-auto min-h-5 shrink text-start wrap-anywhere whitespace-normal">
                    {badge}
                </Badge>
            {/if}
        </div>
        {#each lines as line (line)}<span class="text-sm text-muted-foreground">{line}</span>{/each}
    </div>
    <Button variant="ghost" onclick={() => onAction()} aria-label={`${action} ${title}`}>{action}</Button>
</li>
