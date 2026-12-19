import { type CustomWidgetProps } from '@halogenhq/core';
import { formatDate } from '@halogenhq/core/formatted-date';
import { DescriptionList, StatusBadge, useFormattingLocale, useTimeZone } from '@halogenhq/react';
import { Link } from '@inertiajs/react';
import type { NextMeetupData } from '../next-meetup.schema';
import { PlaceLink } from './location';

export default function NextMeetup({ data }: CustomWidgetProps<NextMeetupData>) {
    const { words } = data;
    if (!data.title) {
        return <p className="text-sm text-muted-foreground">{words.none}</p>;
    }
    return (
        <div className="flex flex-col gap-3 text-sm pointer-coarse:gap-6" data-next-meetup="">
            <div className="flex items-start justify-between gap-2">
                <p className="font-medium">{data.title}</p>
                <StatusBadge color={data.venue ? 'info' : 'gray'}>{data.venue ? words.inPerson : words.online}</StatusBadge>
            </div>
            <DescriptionList
                items={[
                    { key: 'when', label: words.when, value: <When startsAt={data.startsAt} /> },
                    { key: 'where', label: words.where, value: data.venue ?? words.online },
                ]}
            />
            {data.location && <PlaceLink location={data.location} zoom={15} openMap={words.openMap} />}
            {data.calendarUrl && (
                <Link href={data.calendarUrl} className="relative hit-area underline underline-offset-4">
                    {words.calendar}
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
