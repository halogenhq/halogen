import type { DrawPlanner } from '@halogenhq/core/planner';
import { createCalendar, destroyCalendar, Interaction, ResourceTimeline } from '@event-calendar/core';
import '@event-calendar/core/index.css';
import '@halogenhq/core/planner.css';

export const drawPlanner: DrawPlanner = (target, options) => {
    const planner = createCalendar(target, [ResourceTimeline, Interaction], options);
    return {
        setOptions: (changes) => void planner.setOptions(changes),
        destroy: () => void destroyCalendar(planner),
    };
};
