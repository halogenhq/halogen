import type { DrawPlanner } from '@halogenhq/core/planner';
import { Calendar, Interaction, ResourceTimeline } from '@event-calendar/core';
import { mount, unmount } from 'svelte';
import '@halogenhq/core/planner.css';

// The package gives a Svelte application its component, with its stylesheet, in place of `createCalendar`.
export const drawPlanner: DrawPlanner = (target, options) => {
    const planner = mount(Calendar, {
        target,
        props: { plugins: [ResourceTimeline, Interaction], options },
    }) as Calendar;
    return {
        setOptions: (changes) => void planner.setOptions(changes),
        destroy: () => void unmount(planner),
    };
};
