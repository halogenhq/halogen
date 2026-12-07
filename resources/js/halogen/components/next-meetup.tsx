import { formatDate, type CustomWidgetProps } from '@halogenhq/core';
import { Badge, useTimeZone } from '@halogenhq/react';
import { Link } from '@inertiajs/react';
import type { NextMeetupData } from '../next-meetup.gen';
import { PlaceLink } from './location';

/**
 * The next meetup on the dashboard: its title, whether it meets at a venue or online, when it starts and where, with
 * its venue's map and a link to its month on the Calendar. The panel's badge marks how it meets, and the demo's theme
 * (`Panel::theme`) compiles the details' two-column grid.
 */
export default function NextMeetup({ data }: CustomWidgetProps<NextMeetupData>) {
    if (!data.title) {
        return <p className="text-sm text-muted-foreground">No meetup is planned.</p>;
    }
    return (
        <div className="flex flex-col gap-2 text-sm" data-next-meetup="">
            <div className="flex items-start justify-between gap-2">
                <p className="font-medium">{data.title}</p>
                <Badge variant="outline">{data.venue ? 'In person' : 'Online'}</Badge>
            </div>
            <dl className="grid grid-cols-[auto_1fr] gap-x-3 gap-y-1">
                <dt className="text-muted-foreground">When</dt>
                <dd>
                    <When startsAt={data.startsAt} />
                </dd>
                <dt className="text-muted-foreground">Where</dt>
                <dd>{data.venue ?? 'Online'}</dd>
            </dl>
            {data.location && <PlaceLink value={data.location} zoom={15} />}
            {data.calendarUrl && (
                <Link href={data.calendarUrl} className="underline underline-offset-4">
                    See the month on the Calendar
                </Link>
            )}
        </div>
    );
}

/** When the meetup starts, as the panel's date-time columns show it, in the panel's time zone. */
function When({ startsAt }: { startsAt: string | null }) {
    const timeZone = useTimeZone();
    const date = startsAt ? formatDate('dateTime', startsAt, { timeZone }) : null;
    return date ? (
        <time dateTime={date.machine} title={date.full}>
            {date.text}
        </time>
    ) : null;
}
