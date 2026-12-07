import { formatDate, type CustomPageProps } from '@halogenhq/core';
import { Badge, Button, Card, CardContent, toast, useIsRequesting, useTimeZone } from '@halogenhq/react';
import { HttpResponseError } from '@inertiajs/core';
import { Link, router, useHttp } from '@inertiajs/react';
import { useState } from 'react';
import type { CalendarDay, CalendarEvent, CalendarProps, MovedMeetup, MoveMeetupInput } from '../calendar.gen';

/**
 * The month's published posts and meetups as a month grid, Monday first, on a card inside the panel's layout, which
 * shows the page's title, with links to the months before and after it, which reload only the grid. Each event links
 * to the record's page that the user may open, and its time reads as the panel's columns show times. An organiser
 * drags a meetup onto another day to move it there. The panel's card, badge and button draw it, and the demo's theme
 * (`Panel::theme`) compiles its own utilities, such as the grid's fixed layout and its days' height.
 */
export default function Calendar({ props }: CustomPageProps<CalendarProps>) {
    const move = useMove(props.moveUrl);
    return (
        <Card>
            <CardContent className="flex flex-col gap-3 overflow-x-auto">
                <nav aria-label="Months" className="flex items-center justify-between gap-2">
                    <MonthLink month={props.previousMonth} rel="prev" />
                    <h2 className="font-medium">{monthName(props.month)}</h2>
                    <MonthLink month={props.nextMonth} rel="next" />
                </nav>
                <table className="w-full min-w-2xl table-fixed text-sm" data-calendar={props.month}>
                    <caption className="sr-only">Posts and meetups in {monthName(props.month)}</caption>
                    <thead>
                        <tr>
                            {props.weeks[0].map((day) => (
                                <th
                                    key={day.date}
                                    scope="col"
                                    className="px-2 py-1 text-start font-medium text-muted-foreground"
                                >
                                    {weekday(day.date)}
                                </th>
                            ))}
                        </tr>
                    </thead>
                    <tbody>
                        {props.weeks.map((week) => (
                            <tr key={week[0].date}>
                                {week.map((day) => (
                                    <Day key={day.date} day={day} move={move} />
                                ))}
                            </tr>
                        ))}
                    </tbody>
                </table>
            </CardContent>
        </Card>
    );
}

/** The month before or after the one shown, as a link that reloads only the grid, with its query's `month`. */
function MonthLink({ month, rel }: { month: string; rel: 'prev' | 'next' }) {
    return (
        <Button
            variant="outline"
            size="sm"
            render={
                <Link
                    href={`?month=${month}`}
                    only={['props']}
                    preserveScroll
                    rel={rel}
                    aria-label={monthName(month)}
                />
            }
        >
            {rel === 'prev' ? `← ${monthName(month)}` : `${monthName(month)} →`}
        </Button>
    );
}

/** How a meetup moves: the meetup being dragged, and the drop that moves it, or none for a user who can't move one. */
type Move = { dragged: number | null; drag: (meetup: number | null) => void; drop: (day: string) => void } | null;

/**
 * The move of a dragged meetup to the day it is dropped on: a request to `url` through Inertia's client, which the
 * panel's other requests wait for, then the server's message in a toast and the grid reloaded. A meetup drags only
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

/**
 * A day's cell: its number, and its events by time, onto which an organiser drops a meetup. Days of the months around
 * it are dimmed.
 */
function Day({ day, move }: { day: CalendarDay; move: Move }) {
    const date = formatDate('date', day.date);
    const [over, setOver] = useState(false);
    const isTarget = move?.dragged != null;
    return (
        <td
            className={`h-24 border p-1 align-top ${day.inMonth ? '' : 'text-muted-foreground'} ${over ? 'bg-muted' : ''}`}
            data-day={day.date}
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
            <time dateTime={day.date} title={date?.full} className="tabular-nums">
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

/** An event: what it is, when, and its title, which links to the record when the user may open it. */
function Event({ event }: { event: CalendarEvent }) {
    const time = formatDate('time', event.at, { timeZone: useTimeZone() });
    const content = (
        <>
            <Badge variant="secondary" className="me-1">
                {event.kind === 'meetup' ? 'Meetup' : 'Post'}
            </Badge>
            {time && (
                <time dateTime={time.machine} title={time.full} className="tabular-nums">
                    {time.text}{' '}
                </time>
            )}
            {event.title}
        </>
    );
    return event.url ? (
        <Link href={event.url} className="block underline-offset-4 hover:underline">
            {content}
        </Link>
    ) : (
        <span className="block">{content}</span>
    );
}

/** A weekday's short name in the viewer's language, from a day of the grid. */
function weekday(date: string): string {
    return new Date(`${date}T00:00:00Z`).toLocaleDateString(undefined, { weekday: 'short', timeZone: 'UTC' });
}

/** The month, as `2026-12`, by name in the viewer's language. */
function monthName(month: string): string {
    return new Date(`${month}-01T00:00:00Z`).toLocaleDateString(undefined, {
        month: 'long',
        year: 'numeric',
        timeZone: 'UTC',
    });
}
