import { isSafeUrl, type Action } from '@halogenhq/core';
import { Link, router } from '@inertiajs/react';
import { Button } from '@ui-sdk/react/button';
import { cn } from 'cn';
import type { MouseEvent } from 'react';
import { isPanelUrl } from '@/components/actions/action-trigger';
import { textColor } from '@/components/columns/color';
import { Icon } from '@/components/icon';
import { buttonVariants } from '@/components/ui/button';

type NotificationActionsProps = {
    actions: Action[];
    /** The panel's path: an action's URL into the panel is an Inertia visit, any other a plain link. */
    panelPath?: string;
    /**
     * Runs when the user picks an action, such as to mark the notification as read. A link's URL opens after it, unless
     * it prevents the click's default. A run of a record action passes `run`, which sends the run: the callback calls
     * it once its own request is done, since the run's visit would cancel a visit still on its way.
     */
    onAction?: (action: Action, event: MouseEvent, run?: () => void) => void;
    /** Closes the notification once the user picks a link, or a run whose action says to close. */
    onClose?: () => void;
};

/**
 * The actions under a notification's body, links and runs of record actions, which show as links unless they say
 * otherwise. A toast shows them outside
 * Inertia's context, which the panel's `Button` reads its messages from, so they are UI SDK's buttons in its styles.
 * The server refuses a notification whose action opens a URL outside the allowed schemes, and the renderer leaves such
 * an action out too.
 */
export function NotificationActions({ actions, panelPath, onAction, onClose }: NotificationActionsProps) {
    const shown = actions.filter((action) => !action.url || isSafeUrl(action.url));
    if (shown.length === 0) return null;
    return (
        <div className="mt-2 flex flex-wrap items-center gap-3">
            {shown.map((action) => (
                <NotificationAction
                    key={action.name}
                    action={action}
                    panelPath={panelPath}
                    onAction={onAction}
                    onClose={onClose}
                />
            ))}
        </div>
    );
}

function NotificationAction({
    action,
    panelPath,
    onAction,
    onClose,
}: { action: Action } & Omit<NotificationActionsProps, 'actions'>) {
    const view = action.view ?? 'link';
    const props = {
        className: cn(
            buttonVariants({
                variant: view === 'iconButton' ? 'ghost' : view === 'link' ? 'link' : 'outline',
                size: view === 'iconButton' ? 'icon-sm' : 'sm',
            }),
            view === 'link' && 'h-auto px-0',
            view !== 'button' && action.color && textColor(action.color),
        ),
        'aria-label': view === 'iconButton' ? action.label : undefined,
        title: action.tooltip ?? (view === 'iconButton' ? action.label : undefined),
        onClick: (event: MouseEvent) => {
            onAction?.(action, event);
            onClose?.();
        },
    };
    const content = (
        <>
            {action.icon && <Icon name={action.icon} />}
            {view !== 'iconButton' && action.label}
        </>
    );
    if (action.runUrl) {
        const runUrl = action.runUrl;
        // The record action's own endpoint authorizes and throttles the run as its button on the record would, and the
        // page shows its toast. The notification stays unless it says to close.
        const run = (event: MouseEvent) => {
            const send = () => router.post(runUrl, {}, { preserveScroll: true });
            if (action.shouldClose) onClose?.();
            if (onAction) onAction(action, event, send);
            else send();
        };
        return (
            <Button {...props} onClick={run}>
                {content}
            </Button>
        );
    }
    if (!action.url) return <Button {...props}>{content}</Button>;
    return (
        <Button {...props} render={link(action.url, action, panelPath)}>
            {content}
        </Button>
    );
}

/** The link to an action's URL: an Inertia link into the panel in the same tab, and a plain link otherwise. */
function link(url: string, action: Action, panelPath: string | undefined) {
    if (action.shouldOpenUrlInNewTab) return <a href={url} target="_blank" rel="noopener noreferrer" />;
    return panelPath && isPanelUrl(url, panelPath) ? <Link href={url} /> : <a href={url} />;
}
