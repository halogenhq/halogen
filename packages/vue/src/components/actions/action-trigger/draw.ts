import { type Action, type ActionView, type RecordActionState, type Translator } from '@halogenhq/core';
import { triggerLook, type TriggerLook } from '@halogenhq/core/action-items';
import type { Component } from 'vue';
import type { ActionButtonProps } from '@/components/patterns/action-button.vue';
import { linkOf } from './context';

export interface ActionTriggerProps {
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
}

export type TriggerButtonProps = ActionButtonProps & { type?: 'button'; 'aria-label'?: string };

export type DrawnTrigger = TriggerLook & { link?: [string | Component, Record<string, string>] };

export function drawTrigger(
    props: ActionTriggerProps,
    t: Translator,
    isPanelUrl: (url: string) => boolean,
): DrawnTrigger {
    const look = triggerLook(props, t);
    const { url, disabled } = props.state;
    return {
        ...look,
        link: url && !disabled && !look.action.inModal ? linkOf(url, look.action, isPanelUrl) : undefined,
    };
}
