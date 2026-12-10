/**
 * The entry `@halogenhq/core/stepper`: the row of a wizard's steps, as UI SDK's stepper pattern has it, a list of
 * buttons with one tab stop. The arrow keys, Home and End move along the steps, the open one has
 * `aria-current="step"`, and a step that the user can't open yet is `aria-disabled`, so that it keeps the focus the
 * arrows give it and says why it doesn't open. A renderer draws its parts: the list and its steps. Only the wizard's
 * chunk imports it, so the shell leaves it out.
 */

import { createChange, createRovingFocus, definePrimitive, type ChangeDetails } from '@ui-sdk/core';

/** The options of a stepper: its open step, and the callback that opens another. */
export type StepperOptions = {
    /** The key of the open step. */
    value?: string;
    /** Opens the step of `value`, which the user pressed. */
    onValueChange?: (value: string, details: ChangeDetails<'item-press'>) => void;
};

type StepperState = { value: string; focused: string | null };

type StepProps = {
    value: string;
    /** Whether the user can't open the step yet, as one past those they reached. */
    disabled?: boolean;
};

/**
 * The steps of a wizard. Tab lands on the open step, the arrows move along the row in the reading direction, and a
 * press opens a step the user may open. A step past those the user reached takes the focus but doesn't open.
 */
export const stepper = definePrimitive({
    name: 'stepper',
    options: { value: 'string', onValueChange: 'callback' },
    controlled: ['value'],
    state: (options: StepperOptions): StepperState => ({
        value: options.value ?? '',
        focused: null,
    }),
    sync: (options) => (options.value === undefined ? {} : { value: options.value }),
    api: (context) => {
        const change = createChange(context);
        return {
            roving: createRovingFocus<StepperState, StepProps>(context, {
                slot: 'step',
                key: 'focused',
                orientation: () => 'horizontal',
                remember: false,
                disabled: (step) => !!step.props.disabled,
                preferred: (step) => step.key === context.store.get().value,
                claims: (state, step) => step.key === state.value,
            }),
            open: (key: string, event?: Event) => change('value', key, { reason: 'item-press', event }),
        };
    },
    slots: (slot) => ({
        root: slot({
            keys: { none: 'Each step takes the keys that move along the row.' },
        }),
        step: slot<StepProps>({
            role: 'button',
            focus: 'roving',
            props: { value: 'string', disabled: 'boolean' },
            attrs: (state, part) => ({
                type: 'button',
                tabindex: part.api.roving.tabIndex(state, part),
                'aria-current': part.key === state.value ? 'step' : undefined,
                'aria-disabled': part.props.disabled ? 'true' : undefined,
            }),
            press: ({ api, key, props }, event) => {
                if (!props.disabled) api.open(key, event);
            },
            on: {
                keydown: (event, { el, api }) => {
                    if (el) api.roving.keydown(event as KeyboardEvent, el);
                },
            },
            bind: (el, part) => part.api.roving.bind(el, part),
        }),
    }),
    agent: { actions: [] },
});
