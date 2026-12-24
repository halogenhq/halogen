<script module lang="ts">
    import type { Callout, MessageKey, Status } from '@halogenhq/core';
    import CircleAlertIcon from '@lucide/svelte/icons/circle-alert';
    import CircleCheckIcon from '@lucide/svelte/icons/circle-check';
    import CircleXIcon from '@lucide/svelte/icons/circle-x';
    import InfoIcon from '@lucide/svelte/icons/info';

    const statusIcons: Record<Status, typeof InfoIcon> = {
        success: CircleCheckIcon,
        warning: CircleAlertIcon,
        danger: CircleXIcon,
        info: InfoIcon,
    };

    // What screen readers hear before the heading.
    const statusLabels: Record<Status, MessageKey> = {
        success: 'forms.callout.statuses.success',
        warning: 'forms.callout.statuses.warning',
        danger: 'forms.callout.statuses.danger',
        info: 'forms.callout.statuses.info',
    };
</script>

<script lang="ts">
    import { colorClass } from '@halogenhq/core';
    import { ActionsRow } from '@/components/fields/form-actions';
    import Icon from '@/components/icon.svelte';
    import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';

    // A note, not an alert, so that showing it as the user edits the form doesn't interrupt them.
    let { component }: { component: Callout } = $props();
    const t = useTranslator();
</script>

<!-- The control actions' small buttons (h-7) sit over the heading's row, so the callout keeps their height between its
insets (py-2) when the heading alone would be shorter. -->
<Alert
    role="note"
    class={cn(
        colorClass(component.color ?? component.status ?? 'gray', 'surface'),
        !!component.controlActions?.length && 'min-h-11',
    )}
>
    {#if component.icon}
        <Icon name={component.icon} aria-hidden="true" />
    {:else if component.status}
        {@const StatusIcon = statusIcons[component.status]}
        <StatusIcon aria-hidden="true" />
    {/if}
    <AlertTitle role="heading" aria-level={3}>
        {#if component.status}<span class="sr-only">{t(statusLabels[component.status])}</span>{/if}
        {component.heading}
    </AlertTitle>
    {#if component.description}
        <!-- The muted gray loses 4.5:1 against a tinted background. -->
        <AlertDescription class="text-foreground/80">{component.description}</AlertDescription>
    {/if}
    {#if component.controlActions?.length}
        <div data-slot="alert-action" class="absolute end-2 top-2">
            <ActionsRow actions={component.controlActions} />
        </div>
    {/if}
    {#if component.footerActions?.length}
        <ActionsRow actions={component.footerActions} class="mt-2 group-has-[>svg]/alert:col-start-2" />
    {/if}
</Alert>
