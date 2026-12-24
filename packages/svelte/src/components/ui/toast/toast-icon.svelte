<script lang="ts">
    import CircleCheckIcon from '@lucide/svelte/icons/circle-check';
    import InfoIcon from '@lucide/svelte/icons/info';
    import LoaderCircleIcon from '@lucide/svelte/icons/loader-circle';
    import OctagonXIcon from '@lucide/svelte/icons/octagon-x';
    import TriangleAlertIcon from '@lucide/svelte/icons/triangle-alert';

    let { type }: { type: string | undefined } = $props();

    const icons = {
        success: CircleCheckIcon,
        info: InfoIcon,
        warning: TriangleAlertIcon,
        error: OctagonXIcon,
        loading: LoaderCircleIcon,
    };
    const classes: Record<string, string> = { error: 'text-destructive', loading: 'animate-spin' };
    const Icon = $derived(icons[type as keyof typeof icons]);
</script>

{#if Icon}
    <span data-slot="toast-icon" class="shrink-0 [&_svg]:pointer-events-none [&_svg:not([class*='size-'])]:size-4">
        <Icon class={type && classes[type]} aria-hidden="true" />
    </span>
{/if}
