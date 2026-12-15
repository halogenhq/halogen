import { formatDate, type CustomPageProps } from '@halogenhq/core';
import { todayIn } from '@halogenhq/core/date-filter';
import {
    Button,
    EmptyState,
    Section,
    StatusBadge,
    toast,
    useFormattingLocale,
    useIsRequesting,
    useTimeZone,
} from '@halogenhq/react';
import { HttpResponseError } from '@inertiajs/core';
import { Link, router, useHttp } from '@inertiajs/react';
import { useState } from 'react';
import type { CalendarDay, CalendarEvent, CalendarProps, MovedMeetup, MoveMeetupInput } from '../calendar.schema';

// The section lays the month out by its own width: a grid, Monday first, once it holds seven readable days, and below
// that the list of the days that have events. The demo's theme (`Panel::theme`) compiles its own utilities, such as the
// grid's fixed layout and its days' height.
export default function Calendar({ props }: CustomPageProps<CalendarProps>) {
    const move = useMove(props.moveUrl);
    const locale = useFormattingLocale();
    const today = todayIn(useTimeZone());
    const name = monthName(props.month, locale);
    const days = props.weeks.flat().filter((day) => day.inMonth && day.events.length > 0);
    return (
        <Section
            title={name}
            actions={
                <nav aria-label="Months" className="flex items-center gap-2">
                    <MonthLink month={props.previousMonth} rel="prev" locale={locale} />
                    <MonthLink month={props.nextMonth} rel="next" locale={locale} />
                </nav>
            }
        >
            <table className="hidden w-full table-fixed text-sm @2xl:table" data-calendar={props.month}>
                <caption className="sr-only">Posts and meetups in {name}</caption>
                <thead>
                    <tr>
                        {props.weeks[0].map((day) => (
                            <th key={day.date} scope="col" className="p-2 text-start font-medium text-muted-foreground">
                                {weekday(day.date, locale)}
                            </th>
                        ))}
                    </tr>
                </thead>
                <tbody>
                    {props.weeks.map((week) => (
                        <tr key={week[0].date}>
                            {week.map((day) => (
                                <Day key={day.date} day={day} isToday={day.date === today} move={move} />
                            ))}
                        </tr>
                    ))}
                </tbody>
            </table>
            <div className="@2xl:hidden">
                {days.length > 0 ? (
                    <ol aria-label={`Posts and meetups in ${name}`} className="flex flex-col divide-y">
                        {days.map((day) => (
                            <Agenda key={day.date} day={day} isToday={day.date === today} />
                        ))}
                    </ol>
                ) : (
                    <EmptyState title="Nothing this month" description={`No post or meetup falls in ${name}.`} />
                )}
            </div>
        </Section>
    );
}

/**
 * The month before or after the one shown, as a link that reloads only the month, with its query's `month`. The link
 * is named by the month it shows, without its arrow.
 */
function MonthLink({ month, rel, locale }: { month: string; rel: 'prev' | 'next'; locale: string }) {
    const short = monthName(month, locale, 'short');
    return (
        <Button
            variant="outline"
            size="sm"
            className="relative hit-area"
            render={
                <Link
                    href={`?month=${month}`}
                    only={['props']}
                    preserveScroll
                    rel={rel}
                />
            }
        >
            {rel === 'prev' && <span aria-hidden="true">←</span>}
            {short}
            {rel === 'next' && <span aria-hidden="true">→</span>}
        </Button>
    );
}

/** How a meetup moves: the meetup being dragged, and the drop that moves it, or none for a user who can't move one. */
type Move = { dragged: number | null; drag: (meetup: number | null) => void; drop: (day: string) => void } | null;

/**
 * The move of a dragged meetup to the day it is dropped on: a request to `url` through Inertia's client, which the
 * panel's other requests wait for, then the server's message in a toast and the month reloaded. A meetup drags only
 * while no request is in flight, so that the move never races a save for the session.
 */
function useMove(url: string | null): Move {
    const [dragged, drag] = useState<number | null>(null);
    const requesting = useIsRequesting();
    const http = useHttp<MoveMeetupInput, MovedMeetup>({ meetup: 0, day: '' });
    if (!url) return null;
    return {
        dragged: requesting ? null : dragged,
        drag,
        drop: (day) => {
            if (dragged === null || requesting) return;
            const meetup = dragged;
            drag(null);
            http.transform(() => ({ meetup, day }));
            http.post(url).then(
                ({ message }) => {
                    void toast({ status: 'success', title: message });
                    router.reload({ only: ['props'] });
                },
                (error: unknown) => void toast({ status: 'danger', title: refusal(error) }),
            );
        },
    };
}

/** Why a move failed: the server's message, such as its policy's, or else that the meetup stays where it was. */
function refusal(error: unknown): string {
    if (error instanceof HttpResponseError) {
        try {
            const { message } = JSON.parse(error.response.data) as { message?: unknown };
            if (typeof message === 'string' && message) return message;
        } catch {
            // Not JSON, such as a proxy's error page.
        }
    }
    return 'The meetup stays on its day.';
}

const TODAY = 'bg-primary-subtle font-medium text-primary-text';

// Days of the months around it are dimmed. Each day's number keeps its chip's inset outside the cell's padding, so it
// lines up with its weekday's name, today's chip filled or not.
function Day({ day, isToday, move }: { day: CalendarDay; isToday: boolean; move: Move }) {
    const date = formatDate(day.date, { format: 'date', locale: useFormattingLocale() });
    const [over, setOver] = useState(false);
    const isTarget = move?.dragged != null;
    return (
        <td
            className={`h-24 border p-2 align-top ${day.inMonth ? '' : 'text-muted-foreground'} ${over ? 'bg-muted' : ''}`}
            data-day={day.date}
            aria-current={isToday ? 'date' : undefined}
            onDragOver={(event) => {
                if (!isTarget) return;
                event.preventDefault();
                setOver(true);
            }}
            onDragLeave={() => setOver(false)}
            onDrop={(event) => {
                event.preventDefault();
                setOver(false);
                move?.drop(day.date);
            }}
        >
            <time
                dateTime={day.date}
                title={date?.full}
                className={`-ms-1.5 rounded-md px-1.5 tabular-nums ${isToday ? TODAY : ''}`}
            >
                {Number(day.date.slice(8))}
            </time>
            {day.events.length > 0 && (
                <ul className="mt-1 flex flex-col gap-1">
                    {day.events.map((event, index) => (
                        <li
                            key={index}
                            draggable={!!move && event.meetup !== null}
                            onDragStart={(drag) => {
                                drag.dataTransfer.effectAllowed = 'move';
                                move?.drag(event.meetup);
                            }}
                            onDragEnd={() => move?.drag(null)}
                        >
                            <Event event={event} />
                        </li>
                    ))}
                </ul>
            )}
        </td>
    );
}

function Agenda({ day, isToday }: { day: CalendarDay; isToday: boolean }) {
    const locale = useFormattingLocale();
    const date = formatDate(day.date, { format: 'date', locale });
    return (
        <li className="flex flex-col gap-2 py-3 first:pt-0 last:pb-0" aria-current={isToday ? 'date' : undefined}>
            <time dateTime={day.date} title={date?.full} className={`text-label ${isToday ? 'text-primary-text' : ''}`}>
                {longDay(day.date, locale)}
            </time>
            <ul className="flex flex-col gap-2 text-sm">
                {day.events.map((event, index) => (
                    <li key={index}>
                        <Event event={event} />
                    </li>
                ))}
            </ul>
        </li>
    );
}

/** An event: what it is, when, and its title, which links to the record when the user may open it. */
function Event({ event }: { event: CalendarEvent }) {
    const time = formatDate(event.at, { format: 'time', locale: useFormattingLocale(), timeZone: useTimeZone() });
    const content = (
        <>
            <StatusBadge color={event.kind === 'meetup' ? 'info' : 'gray'} className="me-1">
                {event.kind === 'meetup' ? 'Meetup' : 'Post'}
            </StatusBadge>
            {time && (
                <time dateTime={time.machine} title={time.full} className="tabular-nums">
                    {time.text}{' '}
                </time>
            )}
            {event.title}
        </>
    );
    // A long title wraps within its day, so that one event never widens or heightens a whole week.
    const shape = 'line-clamp-3 wrap-anywhere';
    return event.url ? (
        <Link href={event.url} title={event.title} className={`${shape} underline-offset-4 hover:underline`}>
            {content}
        </Link>
    ) : (
        <span title={event.title} className={shape}>
            {content}
        </span>
    );
}

/** A weekday's short name in the panel's `locale`, from a day of the grid. */
function weekday(date: string, locale: string): string {
    return new Date(`${date}T00:00:00Z`).toLocaleDateString(locale, { weekday: 'short', timeZone: 'UTC' });
}

/** A day of the list, as its weekday, its day and its month in the panel's `locale`. */
function longDay(date: string, locale: string): string {
    return new Date(`${date}T00:00:00Z`).toLocaleDateString(locale, {
        weekday: 'long',
        day: 'numeric',
        month: 'long',
        timeZone: 'UTC',
    });
}

/** The month, as `2026-12`, by name in the panel's `locale`, in full or short. */
function monthName(month: string, locale: string, style: 'long' | 'short' = 'long'): string {
    return new Date(`${month}-01T00:00:00Z`).toLocaleDateString(locale, {
        month: style,
        year: 'numeric',
        timeZone: 'UTC',
    });
}
