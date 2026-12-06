import { formatDate } from '@halogenhq/core';
import { Badge, useTimeZone } from '@halogenhq/react';
import { createElement as h } from 'react';
import { LocationEntry } from './location.js';

/**
 * The next meetup on the dashboard: its title, whether it meets at a venue or online, when it starts and where, with
 * its venue's map. The panel's badge marks how it meets, and the demo's theme (`Panel::theme`) compiles the details'
 * two-column grid.
 *
 * @param {import('@halogenhq/core').CustomWidgetProps<import('../../../resources/js/halogen/next-meetup.gen').NextMeetupData>} props
 */
export default function NextMeetup({ data }) {
    if (!data.title) {
        return h('p', { className: 'text-sm text-muted-foreground' }, 'No meetup is planned.');
    }
    return h(
        'div',
        { className: 'flex flex-col gap-2 text-sm', 'data-next-meetup': '' },
        h(
            'div',
            { className: 'flex items-start justify-between gap-2' },
            h('p', { className: 'font-medium' }, data.title),
            h(Badge, { variant: 'outline' }, data.venue ? 'In person' : 'Online'),
        ),
        h(
            'dl',
            { className: 'grid grid-cols-[auto_1fr] gap-x-3 gap-y-1' },
            h('dt', { className: 'text-muted-foreground' }, 'When'),
            h('dd', null, h(When, { startsAt: data.startsAt })),
            h('dt', { className: 'text-muted-foreground' }, 'Where'),
            h('dd', null, data.venue ?? 'Online'),
        ),
        data.location ? h(LocationEntry, { component: { props: { zoom: 15 } }, value: data.location }) : null,
    );
}

/** When the meetup starts, as the panel's date-time columns show it, in the panel's time zone. */
function When({ startsAt }) {
    const timeZone = useTimeZone();
    const date = startsAt ? formatDate('dateTime', startsAt, { timeZone }) : null;
    return date ? h('time', { dateTime: date.machine, title: date.full }, date.text) : null;
}
