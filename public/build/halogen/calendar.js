import { createElement as h } from 'react';

/**
 * The month's published posts and meetups, day by day, inside the panel's layout, which shows the page's title.
 *
 * @param {import('@halogenhq/react').CustomPageProps<import('../../../resources/js/halogen/calendar.gen').CalendarProps>} props
 */
export default function Calendar({ props }) {
    const days = new Map();
    for (const event of props.events) {
        const day = event.at.slice(0, 10);
        days.set(day, [...(days.get(day) ?? []), event]);
    }
    if (days.size === 0) {
        return h('p', { className: 'text-sm text-muted-foreground' }, `Nothing is scheduled in ${props.month}.`);
    }
    return h(
        'ol',
        { className: 'flex max-w-2xl flex-col gap-4', 'data-calendar': props.month },
        [...days].map(([day, events]) =>
            h(
                'li',
                { key: day, className: 'rounded-lg border bg-card p-4' },
                h('h2', { className: 'text-sm font-medium' }, day),
                h(
                    'ul',
                    { className: 'mt-2 flex flex-col gap-1 text-sm' },
                    events.map((event, index) =>
                        h(
                            'li',
                            { key: index },
                            h('span', { className: 'text-muted-foreground' }, event.kind === 'meetup' ? 'Meetup: ' : 'Post: '),
                            event.title,
                        ),
                    ),
                ),
            ),
        ),
    );
}
