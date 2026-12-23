import { createPopoverController, type PopoverController } from '@ui-sdk/react/popover';
import { renderElement } from '@ui-sdk/react/primitive';
import { useShortcutHint } from '@ui-sdk/react/shortcuts';
import { createTooltipController, type TooltipController } from '@ui-sdk/react/tooltip';
import { createContext, use, useId, useState, type ComponentProps, type ReactElement, type ReactNode } from 'react';
import { flushSync } from 'react-dom';
import { Kbd } from '@/components/ui/kbd';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';

type Controllers = { tip: TooltipController<ReactNode>; reason: PopoverController<string> };

const SharedTipsContext = createContext<Controllers | null>(null);

// As long as a tooltip's delay, in milliseconds.
const REASON_DELAY = 600;

// One tooltip and one popover for every `Tip` and `Reason` in `children`, such as a table's rows, which each open on
// the trigger that asks.
export function SharedTips({ children }: { children: ReactNode }) {
    const [controllers] = useState((): Controllers => ({
        tip: createTooltipController<ReactNode>(),
        reason: createPopoverController<string>(),
    }));
    const [text, setText] = useState<ReactNode>();
    return (
        <SharedTipsContext value={controllers}>
            {children}
            <Tooltip
                controller={controllers.tip}
                type="description"
                // UI SDK places the tooltip by its size as it opens: a text that rendered later would grow it over its
                // trigger, whose click it would take.
                onPayloadChange={(payload) => flushSync(() => setText(payload as ReactNode))}
            >
                <TooltipContent>{text}</TooltipContent>
            </Tooltip>
            <Popover controller={controllers.reason} openOnHover delay={REASON_DELAY}>
                <ReasonContent>{(state) => state.payload as string}</ReasonContent>
            </Popover>
        </SharedTipsContext>
    );
}

type TipProps = {
    text: ReactNode;
    // Whether the text names its trigger, which has no name of its own, or describes it.
    type?: 'label' | 'description';
    // The element that shows the tooltip, a button without one.
    render?: ReactElement;
    className?: string;
    children?: ReactNode;
    // Where the tooltip renders, when a place can't hold it beside its trigger.
    container?: HTMLElement;
};

export function Tip({ text, type, render, container, ...trigger }: TipProps) {
    const shared = use(SharedTipsContext);
    const id = useId();
    if (!shared)
        return (
            <Tooltip type={type}>
                <TooltipTrigger render={render} {...trigger} />
                <TooltipContent container={container}>{text}</TooltipContent>
            </Tooltip>
        );
    // A shared tooltip refers to the trigger that opened it alone, so each one is named or described by its own copy.
    const reference = type === 'label' ? 'aria-labelledby' : 'aria-describedby';
    return (
        <>
            <TooltipTrigger
                controller={shared.tip}
                payload={text}
                render={(props, state) =>
                    renderElement('button', { ...props, 'aria-describedby': undefined, [reference]: id }, render, state)
                }
                {...trigger}
            />
            <span id={id} hidden>
                {text}
            </span>
        </>
    );
}

type NameTipProps = Omit<ComponentProps<typeof TooltipTrigger>, 'render' | 'controller' | 'payload'> & {
    name: string;
    // The shortcut that does the same, in UI SDK's syntax.
    keys?: string;
    render: ReactElement;
    container?: HTMLElement;
};

// Shows the name of a control that is an icon alone, with its shortcut.
export function NameTip({ name, keys, render, container, ...trigger }: NameTipProps) {
    const shared = use(SharedTipsContext);
    const hint = useShortcutHint(keys ?? '');
    const content = (
        <>
            {name}
            {keys && <Kbd>{hint.text}</Kbd>}
        </>
    );
    const named = (
        <TooltipTrigger
            controller={shared?.tip}
            payload={shared ? content : undefined}
            aria-label={name}
            aria-keyshortcuts={keys ? hint.ariaKeyshortcuts : undefined}
            // The name is the control's own, so the tooltip doesn't say it again.
            render={(props, state) =>
                renderElement(
                    'button',
                    { ...props, 'aria-describedby': undefined, 'aria-labelledby': undefined },
                    render,
                    state,
                )
            }
            {...trigger}
        />
    );
    if (shared) return named;
    return (
        <Tooltip type="label">
            {named}
            <TooltipContent container={container}>{content}</TooltipContent>
        </Tooltip>
    );
}

// Why a trigger is disabled, which its description says, and a popover that a tap or Enter opens too, since a touch
// screen shows no tooltip.
export function Reason({
    text,
    render,
    container,
    children,
}: Omit<TipProps, 'text' | 'type' | 'className'> & { text: string }) {
    const shared = use(SharedTipsContext);
    const id = useId();
    const trigger = (
        <>
            <PopoverTrigger controller={shared?.reason} payload={text} aria-describedby={id} render={render}>
                {children}
            </PopoverTrigger>
            <span id={id} hidden>
                {text}
            </span>
        </>
    );
    if (shared) return trigger;
    return (
        <Popover openOnHover delay={REASON_DELAY}>
            {trigger}
            <ReasonContent container={container}>{text}</ReasonContent>
        </Popover>
    );
}

function ReasonContent(props: ComponentProps<typeof PopoverContent>) {
    return <PopoverContent side="top" initialFocus="none" className="w-auto max-w-xs px-2 py-1 text-xs" {...props} />;
}
