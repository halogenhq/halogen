import { type Action, colorClass, isSafeUrl, isPanelUrl } from '@halogenhq/core';
import { Link, router } from '@inertiajs/react';
import { Button as BareButton } from '@ui-sdk/react/button';
import type { ComponentProps, MouseEvent } from 'react';
import { Icon } from '@/components/icon';
import { Button, type ButtonProps } from '@/components/patterns/button';
import { cn } from '@/lib/cn';
import { toastErrors } from '@/lib/writes';

type NotificationActionsProps = {
    actions: Action[];
    // An action's URL into the panel is an Inertia visit, any other a plain link.
    panelPath?: string;
    // A link's URL opens after it unless it prevents the click's default. A run passes `run`, which the callback calls
    // once its own request is done, since the run's visit would cancel a visit still on its way.
    onAction?: (action: Action, event: MouseEvent, run?: () => void) => void;
    // The server failed the action's run and says that it may be tried again.
    onFailure?: (action: Action) => void;
    onClose?: () => void;
};

// The actions alone, which the caller lays out in its own row, beside a toast's own button. The renderer leaves out an
// action whose URL could run script, as the server refuses it.
export function NotificationActions({ actions, panelPath, onAction, onFailure, onClose }: NotificationActionsProps) {
    return actions
        .filter((action) => !action.url || isSafeUrl(action.url))
        .map((action) => (
            <NotificationAction
                key={action.name}
                action={action}
                panelPath={panelPath}
                onAction={onAction}
                onFailure={onFailure}
                onClose={onClose}
            />
        ));
}

// The action that a notification's title links to: its first page. A danger action, a run and a link to a new tab, such as
// a download, keep a control that says what it does.
export function mainAction(actions: Action[] | undefined): Action | undefined {
    return actions?.find(
        (action) =>
            !!action.url &&
            isSafeUrl(action.url) &&
            !action.runUrl &&
            !action.openUrlInNewTab &&
            action.color !== 'danger',
    );
}

export function NotificationLink({
    action,
    panelPath,
    onAction,
    onClose,
    ...props
}: { action: Action } & Pick<NotificationActionsProps, 'panelPath' | 'onAction' | 'onClose'> &
    Omit<ComponentProps<typeof BareButton>, 'action' | 'render' | 'onClick'>) {
    return (
        <BareButton
            {...props}
            onClick={(event: MouseEvent) => {
                onAction?.(action, event);
                onClose?.();
            }}
            render={link(action.url!, action, panelPath)}
        />
    );
}

function NotificationAction({
    action,
    panelPath,
    onAction,
    onFailure,
    onClose,
}: { action: Action } & Omit<NotificationActionsProps, 'actions'>) {
    const view = action.view ?? 'link';
    const solid = !!action.color && !action.outlined;
    const props: ButtonProps = {
        variant: view === 'iconButton' ? 'ghost' : view === 'link' ? 'link' : solid ? 'primary' : 'outline',
        size: 'sm',
        iconOnly: view === 'iconButton',
        className: cn(
            // A link keeps the row's height, and reaches the target size beyond its box.
            view === 'link' && 'relative h-control-sm hit-area',
            action.color &&
                colorClass(action.color, view !== 'button' ? 'text' : action.outlined ? 'outline' : 'solid'),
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
            const send = () =>
                router.post(
                    runUrl,
                    {},
                    {
                        preserveScroll: true,
                        onError: toastErrors,
                        onHttpException: ({ headers }) => {
                            if (headers['halogen-undo'] === 'kept') onFailure?.(action);
                        },
                    },
                );
            if (action.close) onClose?.();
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

function link(url: string, action: Action, panelPath: string | undefined) {
    if (action.openUrlInNewTab) return <a href={url} target="_blank" rel="noopener noreferrer" />;
    return panelPath !== undefined && isPanelUrl(url, panelPath) ? <Link href={url} /> : <a href={url} />;
}
