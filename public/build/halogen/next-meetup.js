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
        h('p', { className: 'text-muted-foreground' }, new Date(data.startsAt).toLocaleString()),
        h('p', null, data.venue ?? 'Online'),
        data.location ? h(LocationEntry, { component: { props: { zoom: 15 } }, value: data.location }) : null,
    );
}
