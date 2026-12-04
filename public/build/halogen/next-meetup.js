import { formatDate } from '@halogenhq/react';
import { createElement as h } from 'react';
import { LocationEntry } from './location.js';

/**
 * The next meetup on the dashboard: its title, when it starts, and where, with its venue's map.
 *
 * @param {import('@halogenhq/react').CustomWidgetProps<import('../../../resources/js/halogen/next-meetup.gen').NextMeetupData>} props
 */
export default function NextMeetup({ data }) {
    if (!data.title) {
        return h('p', { className: 'text-sm text-muted-foreground' }, 'No meetup is planned.');
    }
    return h(
        'div',
        { className: 'flex flex-col gap-1 text-sm', 'data-next-meetup': '' },
        h('p', { className: 'font-medium' }, data.title),
        h('p', { className: 'text-muted-foreground' }, when(data.startsAt)),
        h('p', null, data.venue ?? 'Online'),
        data.location ? h(LocationEntry, { component: { props: { zoom: 15 } }, value: data.location }) : null,
    );
}

/** When the meetup starts, as the panel's date-time columns show it. */
function when(startsAt) {
    const date = startsAt ? formatDate('dateTime', startsAt) : null;
    return date ? h('time', { dateTime: date.machine, title: date.full }, date.text) : null;
}
