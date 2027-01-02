<script module lang="ts">
    import type { Color } from '@halogenhq/core';
    import CircleAlertIcon from '@lucide/svelte/icons/circle-alert';
    import CircleCheckIcon from '@lucide/svelte/icons/circle-check';
    import InfoIcon from '@lucide/svelte/icons/info';
    import TriangleAlertIcon from '@lucide/svelte/icons/triangle-alert';

    export type BannerTone = 'info' | 'success' | 'warning' | 'danger';

    const TONES: Record<BannerTone, { color: Color; icon: typeof InfoIcon }> = {
        info: { color: 'info', icon: InfoIcon },
        success: { color: 'success', icon: CircleCheckIcon },
        warning: { color: 'warning', icon: TriangleAlertIcon },
        danger: { color: 'danger', icon: CircleAlertIcon },
    };
</script>

<script lang="ts">
    import { colorClass } from '@halogenhq/core';
    import type { Snippet } from 'svelte';
    import Content from '@/components/content.svelte';
    import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
    import { cn } from '@/lib/cn';
    import type { Content as Said } from '@/types';

    // A message across its region in its tone's surface, with its icon, title and text, and its actions at the end. A
    // warning or a danger banner is an alert, which a screen reader reads as it appears; the others are a status.
    let {
        tone = 'info',
        title,
        actions,
        class: className,
        children,
    }: {
        tone?: BannerTone;
        title?: Said;
        actions?: Snippet;
        class?: string;
        children?: Snippet;
    } = $props();
    const { color, icon: Icon } = $derived(TONES[tone]);
</script>

<Alert
    role={tone === 'warning' || tone === 'danger' ? 'alert' : 'status'}
    data-tone={tone}
    class={cn(colorClass(color, 'surface'), className)}
>
    <div class="flex min-w-0 flex-wrap items-center gap-x-4 gap-y-2">
        <!-- The icon stands by the text's first line, however tall the actions make the row. -->
        <div class="flex min-w-0 grow basis-64 gap-2">
            <Icon aria-hidden="true" class="mt-0.5 size-4 shrink-0" />
            <div class="min-w-0 flex-1">
                {#if title}
                    <AlertTitle><Content of={title} /></AlertTitle>
                {/if}
                <!-- The muted gray loses 4.5:1 against a tinted background. -->
                {#if children}<AlertDescription class="text-current">{@render children()}</AlertDescription>{/if}
            </div>
        </div>
        {#if actions}<div class="ms-auto flex flex-wrap gap-2">{@render actions()}</div>{/if}
    </div>
</Alert>
