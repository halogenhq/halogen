import { builtinName, hasOwnIcon, type Action, type ActionView, type RecordActionState } from '@halogenhq/core';
import type { Translator } from '@halogenhq/core';
import { actionLabel } from '@/components/actions/builtin-actions';
import type { ActionButtonProps } from '@/components/patterns/action-button.svelte';
import { ICON_UNTIL, linkOf, onRecord, type LinkTarget } from './context';

export type ActionTriggerProps = {
    action: Action;
    state: RecordActionState;
    // What the place draws when the action sets no view: a link in a table's rows, a button in a page's header.
    view: ActionView;
    running: boolean;
    bulk?: boolean;
    // The model a built-in create makes, which names the trigger "New :label".
    modelLabel?: string;
    joined?: boolean;
    // A line of text, as a record's card or an entry's suffix, which the trigger keeps to.
    inline?: boolean;
    // A field's hint, whose line of text a link joins as a link, where a ghost button would read as a second label.
    hint?: boolean;
    // The trigger is where the focus returns once the action's modal closes.
    onRun: (trigger: HTMLElement) => void;
};

export type TriggerButtonProps = ActionButtonProps;

export type DrawnTrigger = {
    action: Action;
    view: ActionView;
    label: string;
    button: TriggerButtonProps;
    hasIcon: boolean;
    iconClass?: string;
    tooltip?: string;
    // Why it is disabled.
    reason?: string;
    link?: LinkTarget;
};

export function drawTrigger(
    {
        action: schema,
        state,
        view: fallback,
        bulk,
        joined,
        modelLabel,
        inline,
        hint,
    }: Omit<ActionTriggerProps, 'onRun' | 'running'>,
    t: Translator,
    panelPath: string,
): DrawnTrigger {
    const shown = onRecord(schema, state);
    const label = actionLabel(shown, t, bulk, modelLabel);
    const view = shown.view ?? fallback;
    const builtin = builtinName(shown) !== undefined && !hasOwnIcon(shown);
    // Only an icon can stand for the label, so an action without one shows its label at every width.
    const action = { ...shown, labeledFrom: builtin || shown.icon ? shown.labeledFrom : undefined };
    const { labeledFrom } = action;
    return {
        action,
        view,
        label,
        button: {
            view,
            size: action.size,
            color: action.color,
            outlined: action.outlined,
            joined,
            inline,
            hint,
            'aria-label': view === 'iconButton' || labeledFrom ? label : undefined,
            // The selection bar draws the trigger under a coarse pointer's target.
            class: bulk ? 'relative hit-area' : undefined,
        },
        hasIcon: builtin ? view === 'iconButton' || !!labeledFrom : !!action.icon,
        iconClass: builtin && view !== 'iconButton' && labeledFrom ? ICON_UNTIL[labeledFrom] : undefined,
        // An icon whose label hides, as an icon button's or a narrow container's, shows the label as its tooltip.
        tooltip: state.tooltip ?? action.tooltip ?? (view === 'iconButton' || labeledFrom ? label : undefined),
        reason: state.disabled ? (state.tooltip ?? action.tooltip) : undefined,
        link: state.url && !state.disabled && !action.inModal ? linkOf(state.url, action, panelPath) : undefined,
    };
}
