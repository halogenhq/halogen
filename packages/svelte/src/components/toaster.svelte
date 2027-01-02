<script module lang="ts">
    import { createToaster } from '@/components/ui/toast';

    // It keeps a toast until a region shows it, so a toast added while the `Toaster` still loads shows once it mounts.
    export const toaster = createToaster();
</script>

<script lang="ts">
    import {
        colorClass,
        isWindowBottomCovered,
        subscribeToWindowBottom,
        toastPlacement,
        toastTranslator,
        type Status,
    } from '@halogenhq/core';
    import { requestIdParts } from '@halogenhq/core/error-page';
    import CircleCheckIcon from '@lucide/svelte/icons/circle-check';
    import InfoIcon from '@lucide/svelte/icons/info';
    import LoaderCircleIcon from '@lucide/svelte/icons/loader-circle';
    import OctagonXIcon from '@lucide/svelte/icons/octagon-x';
    import TriangleAlertIcon from '@lucide/svelte/icons/triangle-alert';
    import ErrorText from '@/components/error-text.svelte';
    import { FollowedRun } from '@/components/queued-runs';
    import {
        Toast,
        ToastAction,
        ToastClose,
        ToastContent,
        ToastDescription,
        ToastRegion,
        ToastTitle,
    } from '@/components/ui/toast';
    import { cn } from '@/lib/cn';
    import type { ToastData } from '@/lib/toast';
    import { useIsBelow } from '@/lib/use-breakpoint.svelte';
    import { useSnapshot } from '@/lib/use-snapshot.svelte';

    const statuses: Record<Status, typeof InfoIcon> = {
        success: CircleCheckIcon,
        warning: TriangleAlertIcon,
        danger: OctagonXIcon,
        info: InfoIcon,
    };

    /*
     * The registry's region sits at the bottom end and its toasts rise from there. The region moves to the panel's place,
     * above a form's sticky actions (`--toast-offset-bottom`) and beside a side panel (`--side-panel-inset`), and on the
     * top edge its toasts drop from it instead.
     */
    const REGION =
        'bottom-(--toast-offset-bottom) z-50 sm:max-w-(--toast-max-width) data-[side=top]:top-4 data-[side=top]:bottom-auto sm:data-[align=end]:end-(--toast-offset-end) sm:data-[align=end]:start-auto sm:data-[align=start]:start-4 sm:data-[align=start]:end-auto sm:data-[align=center]:start-0 sm:data-[align=center]:end-(--side-panel-inset) sm:data-[align=center]:mx-auto';
    const TOP = 'end-0 toast-top';

    // The notification's actions and the renderer's own button, such as Retry, share one row under the body, and the
    // close button keeps the top end, which a persistent toast needs.
    const t = toastTranslator();
    const phone = useIsBelow(() => 'sm');
    const covered = useSnapshot({ subscribe: subscribeToWindowBottom, getSnapshot: isWindowBottomCovered }, (is) => is);
    const placement = $derived(toastPlacement(undefined, { phone: phone.current, covered: covered.current }));
</script>

<ToastRegion
    {toaster}
    side={placement.side}
    align={placement.align}
    class={REGION}
    aria-label={t('notifications.heading')}
    pendingAnnouncement={t('controls.pending')}
>
    {#snippet children(toast)}
        {const { status, color, icon, iconColor, actions, run, requestId } = $derived(toast.data as ToastData)}
        {const StatusIcon = $derived(statuses[status])}
        <Toast
            data-halogen-toast={status}
            data-halogen-color={color}
            class={cn(TOP, color && colorClass(color, 'floating'))}
        >
            <ToastContent class="items-start">
                <span
                    data-slot="toast-icon"
                    class={cn(
                        'mt-0.5 shrink-0 [&_svg]:size-4',
                        run
                            ? 'text-muted-foreground'
                            : colorClass(iconColor ?? status, iconColor ? 'text' : 'solidText'),
                    )}
                >
                    {#if run}
                        <LoaderCircleIcon aria-hidden="true" class="animate-spin" />
                    {:else if icon}
                        <icon.Component {...icon.props} />
                    {:else}
                        <StatusIcon aria-hidden="true" />
                    {/if}
                </span>
                <div class="flex min-w-0 flex-1 flex-col gap-1">
                    <ToastTitle class="font-semibold" />
                    {#if run}
                        <FollowedRun id={run} {t} />
                    {:else}
                        <!-- The muted gray loses 4.5:1 against a tinted background. -->
                        <ToastDescription class={cn(color && 'text-foreground/80')} />
                    {/if}
                    {#if requestId}
                        <p class="text-xs text-muted-foreground"><ErrorText parts={requestIdParts(t, requestId)} /></p>
                    {/if}
                    <!-- A space between the two would keep `empty:` from matching. -->
                    <div class="mt-1 flex flex-wrap items-center gap-x-4 gap-y-1 empty:hidden">
                        {#if actions}<actions.Component {...actions.props} />{/if}<ToastAction />
                    </div>
                </div>
                <!-- Its margin takes back what it is taller than the title's line, so it centres on it. -->
                <ToastClose aria-label={t('layout.close')} class="-my-1" />
            </ToastContent>
        </Toast>
    {/snippet}
</ToastRegion>
