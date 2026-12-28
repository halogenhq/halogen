import {
    colorClass,
    isWindowBottomCovered,
    queuedRuns,
    subscribeToWindowBottom,
    toastPlacement,
    toastTranslator,
    type Status,
    type Translator,
} from '@halogenhq/core';
import { requestIdParts } from '@halogenhq/core/error-page';
import { CircleCheckIcon, InfoIcon, LoaderCircleIcon, OctagonXIcon, TriangleAlertIcon } from 'lucide-react';
import { useSyncExternalStore, type ReactNode } from 'react';
import { ErrorText } from '@/components/error-text';
import { RunProgress } from '@/components/queued-runs';
import {
    Toast,
    ToastAction,
    ToastClose,
    ToastContent,
    ToastDescription,
    ToastRegion,
    ToastTitle,
    createToaster,
} from '@/components/ui/toast';
import { useIsBelow } from '@/hooks/use-breakpoint';
import { useSnapshot } from '@/hooks/use-snapshot';
import { cn } from '@/lib/cn';
import type { ToastData } from '@/lib/toast';

// It keeps a toast until a region shows it, so a toast added while the `Toaster` still loads shows once it mounts.
export const toaster = createToaster<ReactNode>();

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

// The notification's actions and the renderer's own button, such as Retry, share one row under the body, and the close
// button keeps the top end, which a persistent toast needs.
export function Toaster() {
    const t = toastTranslator();
    const phone = useIsBelow('sm');
    const covered = useSyncExternalStore(subscribeToWindowBottom, isWindowBottomCovered, () => false);
    const { side, align } = toastPlacement(undefined, { phone, covered });
    return (
        <ToastRegion
            toaster={toaster}
            side={side}
            align={align}
            className={REGION}
            aria-label={t('notifications.heading')}
            pendingAnnouncement={t('controls.pending')}
        >
            {(item) => {
                const { status, icon, iconColor, color, actions, run, requestId } = item.data as ToastData;
                const StatusIcon = statuses[status];
                return (
                    <Toast
                        data-halogen-toast={status}
                        data-halogen-color={color ?? undefined}
                        className={cn(TOP, color && colorClass(color, 'floating'))}
                    >
                        <ToastContent className="items-start">
                            <span
                                data-slot="toast-icon"
                                className={cn(
                                    'mt-0.5 shrink-0 [&_svg]:size-4',
                                    run
                                        ? 'text-muted-foreground'
                                        : colorClass(iconColor ?? status, iconColor ? 'text' : 'solidText'),
                                )}
                            >
                                {run ? (
                                    <LoaderCircleIcon aria-hidden="true" className="animate-spin" />
                                ) : (
                                    (icon ?? <StatusIcon aria-hidden="true" />)
                                )}
                            </span>
                            <div className="flex min-w-0 flex-1 flex-col gap-1">
                                <ToastTitle className="font-semibold" />
                                {/* The muted gray loses 4.5:1 against a tinted background. */}
                                {run ? (
                                    <FollowedRun id={run} t={t} />
                                ) : (
                                    <ToastDescription className={cn(color && 'text-foreground/80')} />
                                )}
                                {requestId && (
                                    <p className="text-xs text-muted-foreground">
                                        <ErrorText parts={requestIdParts(t, requestId)} />
                                    </p>
                                )}
                                <div className="mt-1 flex flex-wrap items-center gap-x-4 gap-y-1 empty:hidden">
                                    {actions}
                                    <ToastAction />
                                </div>
                            </div>
                            {/* Its margin takes back what it is taller than the title's line, so it centres on it. */}
                            <ToastClose aria-label={t('layout.close')} className="-my-1" />
                        </ToastContent>
                    </Toast>
                );
            }}
        </ToastRegion>
    );
}

// It reads the run by itself, as a toast that changes is announced again.
function FollowedRun({ id, t }: { id: string; t: Translator }) {
    const run = useSnapshot(queuedRuns, (runs) => runs.find((run) => run.id === id));
    return run && <RunProgress run={run} t={t} />;
}
