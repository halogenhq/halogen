/** @module @internal */

// `@halogenhq/core/side-panel`: the handle that sizes the side panel beside the page, as the window splitter pattern of
// the WAI-ARIA Authoring Practices has it. Only an open panel loads it, so the shell leaves it out.

import { bindDrag, createChange, definePrimitive, isRTL, type ChangeDetails } from '@ui-sdk/core';

type SidePanelHandleOptions = {
    // The panel's width, in pixels.
    width?: number;
    defaultWidth?: number;
    // As the handle moves, by the pointer or the keys.
    onWidthChange?: (width: number, details: ChangeDetails<'handle-drag' | 'handle-key'>) => void;
    // Once a drag or a key press ends, for keeping the width.
    onWidthCommit?: (width: number) => void;
    min?: number;
    max?: number;
};

type State = { width: number; min: number; max: number };

// How far a key moves the handle, in pixels, and with Shift.
const STEP = 16;
const LARGE_STEP = 64;

const KEYS = ['ArrowLeft', 'ArrowRight', 'Home', 'End'];

// The handle sits at the panel's start side, so moving it toward the page widens the panel: to the left in a
// left-to-right page.
export const sidePanelHandle = definePrimitive({
    name: 'side-panel-handle',
    options: {
        width: 'number',
        defaultWidth: 'number',
        onWidthChange: 'callback',
        onWidthCommit: 'callback',
        min: 'number',
        max: 'number',
    },
    controlled: ['width'],
    state: (options: SidePanelHandleOptions): State => ({
        width: options.width ?? options.defaultWidth ?? 384,
        min: options.min ?? 320,
        max: options.max ?? 768,
    }),
    sync: (options) => ({
        ...(options.width !== undefined && { width: options.width }),
        ...(options.min !== undefined && { min: options.min }),
        ...(options.max !== undefined && { max: options.max }),
    }),
    api: (context) => {
        const change = createChange(context);
        // The width that it asked for, which a controlled width shows only once the renderer passes it back.
        const resize = (width: number, details: { reason: 'handle-drag' | 'handle-key'; event?: Event }) => {
            const { min, max } = context.store.get();
            const next = Math.round(Math.min(max, Math.max(min, width)));
            change('width', next, details);
            return next;
        };
        const commit = (width: number) => context.options().onWidthCommit?.(width);
        return {
            keydown: (event: KeyboardEvent, el: Element) => {
                if (!KEYS.includes(event.key)) return;
                event.preventDefault();
                const { width, min, max } = context.store.get();
                const step = event.shiftKey ? LARGE_STEP : STEP;
                // Toward the page, which is the panel's start side.
                const widens = event.key === (isRTL(el) ? 'ArrowRight' : 'ArrowLeft');
                const next = event.key === 'Home' ? min : event.key === 'End' ? max : width + (widens ? step : -step);
                commit(resize(next, { reason: 'handle-key', event }));
            },
            pointerdown: (event: PointerEvent, el: HTMLElement) => {
                const start = context.store.get().width;
                const from = event.clientX;
                const direction = isRTL(el) ? 1 : -1;
                let last = start;
                return bindDrag(el, event, {
                    onMove: ({ x, event }) => {
                        last = resize(start + (x - from) * direction, { reason: 'handle-drag', event });
                    },
                    onEnd: (_, canceled) => commit(canceled ? resize(start, { reason: 'handle-drag' }) : last),
                    cancelOnEscape: true,
                });
            },
        };
    },
    slots: (slot) => ({
        root: slot({
            role: 'separator',
            focus: 'tab-stop',
            keys: KEYS,
            attrs: (state) => ({
                'aria-orientation': 'vertical',
                'aria-valuenow': String(state.width),
                'aria-valuemin': String(state.min),
                'aria-valuemax': String(state.max),
                tabindex: '0',
            }),
            on: {
                keydown: (event, { el, api }) => {
                    if (el) api.keydown(event as KeyboardEvent, el);
                },
                pointerdown: (event, { el, api }) => {
                    if (el) api.pointerdown(event as PointerEvent, el as HTMLElement);
                },
            },
        }),
    }),
    // The agent bridge is left out of the assistant's phase (D54), so no primitive offers it an action.
    agent: { actions: [] },
});
