import { type CustomWidgetProps } from '@halogenhq/core';
import { formatDate } from '@halogenhq/core/formatted-date';
import { StatusBadge, useFormattingLocale, useTimeZone } from '@halogenhq/react';
import { Link } from '@inertiajs/react';
import type { ReactNode } from 'react';
import type { NextMeetupData } from '../../../schemas/next-meetup.schema';
import { PlaceLink } from './location';

export default function NextMeetup({ data }: CustomWidgetProps<NextMeetupData>) {
    const { words } = data;
    if (!data.title) {
        return <p className="text-sm text-muted-foreground">{words.none}</p>;
    }
    return (
        <div className="@container text-sm" data-next-meetup="">
            <div className="grid grid-cols-2 items-start gap-x-6 gap-y-4 @3xl:grid-cols-[minmax(0,1.4fr)_1fr_1fr_auto]">
                <div className="col-span-full flex flex-wrap items-center gap-x-3 gap-y-1 @3xl:col-span-1 @3xl:self-center">
                    <p className="font-medium">{data.title}</p>
                    <StatusBadge color={data.venue ? 'info' : 'gray'}>
                        {data.venue ? words.inPerson : words.online}
                    </StatusBadge>
                </div>
                <Fact label={words.when}>
                    <When startsAt={data.startsAt} />
                </Fact>
                <Fact label={words.where}>{data.venue ?? words.online}</Fact>
                <div className="col-span-full flex flex-col items-start gap-2 pointer-coarse:gap-6 @3xl:col-span-1">
                    {data.location && <PlaceLink location={data.location} zoom={15} openMap={words.openMap} />}
                    {data.calendarUrl && (
                        <Link href={data.calendarUrl} className="relative hit-area underline underline-offset-4">
                            {words.calendar}
                        </Link>
                    )}
                </div>
            </div>
        </div>
    );
}

function Fact({ label, children }: { label: string; children: ReactNode }) {
    return (
        <dl className="flex min-w-0 flex-col gap-0.5">
            <dt className="text-xs text-muted-foreground">{label}</dt>
            <dd>{children}</dd>
        </dl>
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
