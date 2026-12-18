import { type CustomWidgetProps } from '@halogenhq/core';
import { formatDate } from '@halogenhq/core/formatted-date';
import { DescriptionList, StatusBadge, useFormattingLocale, useTimeZone } from '@halogenhq/react';
import { Link } from '@inertiajs/react';
import type { NextMeetupData } from '../next-meetup.schema';
import { PlaceLink } from './location';

export default function NextMeetup({ data }: CustomWidgetProps<NextMeetupData>) {
    if (!data.title) {
        return <p className="text-sm text-muted-foreground">No meetup is planned.</p>;
    }
    return (
        <div className="flex flex-col gap-3 text-sm" data-next-meetup="">
            <div className="flex items-start justify-between gap-2">
                <p className="font-medium">{data.title}</p>
                <StatusBadge color={data.venue ? 'info' : 'gray'}>{data.venue ? 'In person' : 'Online'}</StatusBadge>
            </div>
            <DescriptionList
                items={[
                    { key: 'when', label: 'When', value: <When startsAt={data.startsAt} /> },
                    { key: 'where', label: 'Where', value: data.venue ?? 'Online' },
                ]}
            />
            {data.location && <PlaceLink location={data.location} zoom={15} />}
            {data.calendarUrl && (
                <Link href={data.calendarUrl} className="underline underline-offset-4">
                    See the month on the Calendar
                </Link>
            )}
        </div>
    );
}

function When({ startsAt }: { startsAt: string | null }) {
    const locale = useFormattingLocale();
    const timeZone = useTimeZone();
    const date = startsAt ? formatDate(startsAt, { format: 'dateTime', locale, timeZone }) : null;
    return date ? (
        <time dateTime={date.machine} title={date.full}>
            {date.text}
        </time>
    ) : null;
}
