import { formatDate } from '@halogenhq/core';
import { Badge, Card, CardContent, useTimeZone } from '@halogenhq/react';
import { Link } from '@inertiajs/react';
import { createElement as h } from 'react';

/**
 * The month's published posts and meetups as a month grid, Monday first, on a card inside the panel's layout, which
 * shows the page's title. Each event links to the record's page that the user may open, and its time reads as the
 * panel's columns show times. The panel's card and badge draw it, and the demo's theme (`Panel::theme`) compiles its
 * own utilities, such as the grid's fixed layout and its days' height, which Halogen's stylesheet doesn't have.
 *
 * @param {import('@halogenhq/core').CustomPageProps<import('../../../resources/js/halogen/calendar.gen').CalendarProps>} props
 */
export default function Calendar({ props }) {
    return h(
        Card,
        null,
        h(
            CardContent,
            { className: 'overflow-x-auto' },
            h(
                'table',
                { className: 'w-full min-w-2xl table-fixed text-sm', 'data-calendar': props.month },
                h('caption', { className: 'sr-only' }, `Posts and meetups in ${month(props.month)}`),
                h(
                    'thead',
                    null,
                    h(
                        'tr',
                        null,
                        props.weeks[0].map((day) =>
                            h(
                                'th',
                                {
                                    key: day.date,
                                    scope: 'col',
                                    className: 'px-2 py-1 text-left font-medium text-muted-foreground',
                                },
                                weekday(day.date),
                            ),
                        ),
                    ),
                ),
                h(
                    'tbody',
                    null,
                    props.weeks.map((week) =>
                        h(
                            'tr',
                            { key: week[0].date },
                            week.map((day) => h(Day, { key: day.date, day })),
                        ),
                    ),
                ),
            ),
        ),
    );
}

/** A day's cell: its number, and its events by time. Days of the months around it are dimmed. */
function Day({ day }) {
    const date = formatDate('date', day.date);
    return h(
        'td',
        { className: `h-24 border p-1 align-top ${day.inMonth ? '' : 'text-muted-foreground'}` },
        h('time', { dateTime: day.date, title: date?.full, className: 'tabular-nums' }, Number(day.date.slice(8))),
        day.events.length > 0
            ? h(
                  'ul',
                  { className: 'mt-1 flex flex-col gap-1' },
                  day.events.map((event, index) => h('li', { key: index }, h(Event, { event }))),
              )
            : null,
    );
}

/** An event: what it is, when, and its title, which links to the record when the user may open it. */
function Event({ event }) {
    const time = formatDate('time', event.at, { timeZone: useTimeZone() });
    const content = [
        h(Badge, { key: 'kind', variant: 'secondary', className: 'me-1' }, event.kind === 'meetup' ? 'Meetup' : 'Post'),
        time
            ? h(
                  'time',
                  { key: 'time', dateTime: time.machine, title: time.full, className: 'tabular-nums' },
                  `${time.text} `,
              )
            : null,
        event.title,
    ];
    return event.url
        ? h(Link, { href: event.url, className: 'block hover:underline underline-offset-4' }, content)
        : h('span', { className: 'block' }, content);
}

/** A weekday's short name in the viewer's language, from a day of the grid. */
function weekday(date) {
    return new Date(`${date}T00:00:00Z`).toLocaleDateString(undefined, { weekday: 'short', timeZone: 'UTC' });
}

/** The month, as `2026-12`, by name in the viewer's language. */
function month(text) {
    return new Date(`${text}-01T00:00:00Z`).toLocaleDateString(undefined, {
        month: 'long',
        year: 'numeric',
        timeZone: 'UTC',
    });
}
