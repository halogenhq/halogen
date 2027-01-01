/** @module @internal */

// `@halogenhq/core/idle`: keeps the member of a panel logged in while they are active, and warns them before one of the
// panel's limits logs them out. The server alone keeps the time. What a tab knows of it is the last answer, so before the warning
// and at the end it asks again, which finds what the member did in another tab or panel.
import { HttpResponseError, router, type PendingVisit } from '@inertiajs/core';
import type { IdleStatus, Panel } from './contract.gen';
import { endSession, hasUnsavedForm, isIdleLogout, leaveForLogin } from './session-ended';
import { shownPanel } from './toast';
import { isTokenMismatch, isUnauthenticated, isVisiting, requestJson } from './writes';

const TICK = 1000;
const WARNING = 60;
const REPORT_EVERY = 60_000;
// A tab in the background ticks once a minute, and one that ticks later slept, with its computer or alone.
const ASLEEP = 90_000;
const RETRY = 5000;
const ANSWER_WITHIN = 10_000;
const ACTIVITIES = ['keydown', 'pointerdown', 'pointermove', 'wheel', 'touchmove'] as const;

type IdleState =
    | { phase: 'active' }
    // `unsaved` tells whether the logout loses what a form on the page holds, and `endsAnyway` whether the login has
    // lasted as long as it may, which staying doesn't change.
    | { phase: 'warning'; secondsLeft: number; unsaved: boolean; endsAnyway: boolean }
    // The page may be out of date or no longer theirs, so nothing of it shows until the server answers.
    | { phase: 'checking' };

type Message = { type: 'active'; at: number } | { type: 'ended' };

const ACTIVE: IdleState = { phase: 'active' };

let state: IdleState = ACTIVE;
let panel: Panel | undefined;
let deadline = Infinity;
let loginDeadline = Infinity;
// The member read that the login ends, and goes on for the time that is left.
let isWarned = false;
// The last activity that the server counted, of this tab or another.
let countedAt = 0;
let reportedAt = 0;
let tickedAt = 0;
let askAgainAt = 0;
let hasActed = false;
let isAsking = false;
let isReporting = false;
let isLoggingOut = false;
let tabs: BroadcastChannel | undefined;
let stopFollowing: (() => void) | undefined;
const listeners = new Set<() => void>();

export const getIdleState = () => state;

export function subscribeToIdleState(listener: () => void): () => void {
    listeners.add(listener);
    return () => void listeners.delete(listener);
}

function show(next: IdleState) {
    const isSame =
        next.phase === state.phase &&
        (next.phase !== 'warning' ||
            (state.phase === 'warning' &&
                next.secondsLeft === state.secondsLeft &&
                next.endsAnyway === state.endsAnyway));
    if (isSame) return;
    state = next;
    for (const listener of listeners) listener();
}

const tell = (message: Message) => tabs?.postMessage(message);
const secondsLeft = () => Math.ceil((Math.min(deadline, loginDeadline) - Date.now()) / 1000);
const endsAnyway = () => loginDeadline <= deadline;
const isLimited = () => Boolean(panel?.idleTimeout || panel?.loginSecondsLeft);

function showTimeLeft() {
    const left = secondsLeft();
    if (left > WARNING) isWarned = false;
    const isQuiet = left > WARNING || (isWarned && endsAnyway());
    show(
        isQuiet ? ACTIVE : { phase: 'warning', secondsLeft: left, unsaved: hasUnsavedForm(), endsAnyway: endsAnyway() },
    );
}

function follow(shown: Panel | undefined) {
    const before = panel;
    panel = shown?.reportsActivity || shown?.loginSecondsLeft ? shown : undefined;
    // A page from the history, or one that a partial reload leaves the panel to, counts from an earlier time.
    loginDeadline = panel?.loginSecondsLeft
        ? Math.min(loginDeadline, Date.now() + panel.loginSecondsLeft * 1000)
        : Infinity;
    if (!panel?.idleTimeout) deadline = Infinity;
    // The page that opened it was an activity.
    else if (before?.idleTimeout !== panel.idleTimeout) deadline = Date.now() + panel.idleTimeout * 1000;
    if (!isLimited()) show(ACTIVE);
}

function leave() {
    show({ phase: 'checking' });
    tell({ type: 'ended' });
    leaveForLogin();
}

// A login that ended before the limit, as with a lost session, keeps the page of an unsaved form. The tab's own time runs
// on, and at its end any `401` leaves, as another tab's visit may have ended the login.
function refuse(failure: unknown) {
    if (!isUnauthenticated(failure)) return false;
    if (isIdleLogout(failure) || state.phase === 'checking' || secondsLeft() <= 0) leave();
    else endSession(failure, state.phase === 'warning');
    return true;
}

// Without an answer, the time that the tab knows of runs on.
function goOnWithout(failure: unknown) {
    const status = failure instanceof HttpResponseError ? failure.response.status : 0;
    if (status === 403 && !isTokenMismatch(failure)) leave();
    // The panel has no limit since a deploy.
    else if (status === 404) {
        panel = undefined;
        show(ACTIVE);
    } else if (state.phase === 'active') showTimeLeft();
}

async function report() {
    if (!panel?.reportsActivity || isReporting) return;
    const { path, idleTimeout } = panel;
    const at = Date.now();
    isReporting = true;
    hasActed = false;
    reportedAt = at;
    try {
        await requestJson<undefined>({
            method: 'post',
            url: `${path}/idle`,
            signal: AbortSignal.timeout(ANSWER_WITHIN),
        });
        countedAt = Math.max(countedAt, at);
        tell({ type: 'active', at });
        if (!idleTimeout) return;
        deadline = Math.max(deadline, at + idleTimeout * 1000);
        showTimeLeft();
    } catch (failure) {
        if (!refuse(failure)) {
            hasActed = true;
            if (idleTimeout) goOnWithout(failure);
        } else if (idleTimeout && state.phase !== 'checking') {
            deadline = Math.max(deadline, at + idleTimeout * 1000);
            showTimeLeft();
        }
    } finally {
        isReporting = false;
    }
}

async function ask() {
    if (!panel || isAsking) return;
    const { path } = panel;
    const at = Date.now();
    isAsking = true;
    askAgainAt = at + RETRY;
    try {
        const status = await requestJson<IdleStatus>({
            method: 'get',
            url: `${path}/idle`,
            signal: AbortSignal.timeout(ANSWER_WITHIN),
        });
        loginDeadline = status.loginSecondsLeft ? at + status.loginSecondsLeft * 1000 : Infinity;
        // Another tab's activity may have come since.
        deadline = status.secondsLeft
            ? Math.max(countedAt + (panel?.idleTimeout ?? 0) * 1000, at + status.secondsLeft * 1000)
            : Infinity;
        // The end comes within the next tick, so the page doesn't show once more before it.
        if (state.phase === 'checking' && secondsLeft() <= 1) askAgainAt = Math.min(deadline, loginDeadline);
        else showTimeLeft();
    } catch (failure) {
        if (!refuse(failure)) goOnWithout(failure);
        else if (state.phase === 'active') showTimeLeft();
    } finally {
        isAsking = false;
    }
}

function check() {
    show({ phase: 'checking' });
    void ask();
}

function tick() {
    const now = Date.now();
    const hasSlept = now - tickedAt > ASLEEP;
    tickedAt = now;
    // What the member did before that is too long ago to count now.
    if (hasSlept) hasActed = false;
    reportActivity();
    if (!isLimited()) return;
    if (state.phase === 'checking') {
        if (now >= askAgainAt) void ask();
    } else if (hasSlept || secondsLeft() <= 0) check();
    else if (state.phase === 'warning') showTimeLeft();
    else if (secondsLeft() <= WARNING && !(isWarned && endsAnyway()))
        void (hasActed && !endsAnyway() ? report() : ask());
}

function act() {
    if (!panel?.reportsActivity || state.phase !== 'active') return;
    hasActed = true;
    reportActivity();
}

// At once, or a minute after the last report. A visit is an activity itself, and a session that the browser's cookie holds
// takes one write at a time.
function reportActivity() {
    if (hasActed && Date.now() - reportedAt >= REPORT_EVERY && !isVisiting()) void report();
}

function hear({ data }: MessageEvent<Message>) {
    if (!panel) return;
    if (data.type === 'ended') {
        if (isLimited()) leaveForLogin();
        return;
    }
    countedAt = Math.max(countedAt, data.at);
    reportedAt = Math.max(reportedAt, data.at);
    if (!panel.idleTimeout) return;
    deadline = Math.max(deadline, data.at + panel.idleTimeout * 1000);
    // A page that waits for the server's answer keeps waiting for it.
    if (state.phase === 'warning') showTimeLeft();
}

const isLogout = ({ method, url }: PendingVisit) => method === 'post' && url.pathname.endsWith('/logout');

function tellLogout() {
    if (isLoggingOut) tell({ type: 'ended' });
    isLoggingOut = false;
}

export function stayLoggedIn(): void {
    void report();
}

// Closes the warning of a login that ends anyway, for what the member has left to do.
export function goOn(): void {
    isWarned = true;
    showTimeLeft();
}

export function logOut(): void {
    if (!panel) return;
    router.post(`${panel.path}/logout`, {}, { onSuccess: () => router.flushAll() });
}

// The renderer follows a panel that `reportsActivity` or has a `loginSecondsLeft`, and a second call returns the first
// one's stop.
export function followIdle(): () => void {
    if (stopFollowing) return stopFollowing;
    tickedAt = reportedAt = Date.now();
    tabs = new BroadcastChannel('halogen.idle');
    tabs.addEventListener('message', hear);
    follow(shownPanel());
    const timer = setInterval(tick, TICK);
    const controller = new AbortController();
    const { signal } = controller;
    // Behind a dialog too, whose layer may keep the event from the page.
    for (const name of ACTIVITIES) window.addEventListener(name, act, { capture: true, passive: true, signal });
    // A page that wakes may paint before its timer's next turn.
    window.addEventListener('focus', tick, { signal });
    window.addEventListener('pageshow', (event) => event.persisted && isLimited() && check(), { signal });
    for (const name of ['visibilitychange', 'resume']) document.addEventListener(name, tick, { signal });
    const stops = [
        router.on('navigate', ({ detail: { page } }) => follow((page.props as { panel?: Panel }).panel)),
        router.on('start', ({ detail: { visit } }) => {
            isLoggingOut ||= isLogout(visit);
        }),
        // The logout leads out of the panel's pages.
        router.on('location', tellLogout),
        router.on('finish', ({ detail: { visit } }) => {
            if (isLogout(visit)) isLoggingOut = false;
        }),
    ];
    const stop = () => {
        // The login page takes the place of the panel's before the visit finishes.
        tellLogout();
        clearInterval(timer);
        controller.abort();
        for (const each of stops) each();
        tabs?.close();
        tabs = panel = stopFollowing = undefined;
        hasActed = isAsking = isReporting = isWarned = false;
        countedAt = 0;
        deadline = loginDeadline = Infinity;
        show(ACTIVE);
    };
    stopFollowing = stop;
    return stop;
}
