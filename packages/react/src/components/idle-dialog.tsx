import { localeOf, shownPanel } from '@halogenhq/core';
import { followIdle, getIdleState, goOn, logOut, stayLoggedIn, subscribeToIdleState } from '@halogenhq/core/idle';
import { useEffect, useRef, useSyncExternalStore } from 'react';
import { AlertDialogAction, AlertDialogContent } from '@/components/patterns/alert-dialog';
import { Spinner } from '@/components/patterns/spinner';
import {
    AlertDialog,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
} from '@/components/ui/alert-dialog';

// WCAG 2.2.1 gives a user 20 seconds to answer.
const REMINDER = 20;

// Over the whole window, on a phone too, and at once.
const COVER =
    'inset-0! h-dvh max-h-none! max-w-none! translate-none! place-content-center justify-items-center rounded-none! bg-background ring-0 data-open:animate-none';

// Follows the member's activity for as long as it is mounted.
export function IdleDialog() {
    const state = useSyncExternalStore(subscribeToIdleState, getIdleState, getIdleState);
    const stay = useRef<HTMLButtonElement>(null);
    useEffect(() => followIdle(), []);
    const panel = shownPanel();
    if (!panel || state.phase === 'active') return null;
    const { t } = localeOf(panel);

    if (state.phase === 'checking')
        return (
            <AlertDialog key="checking" open>
                <AlertDialogContent className={COVER}>
                    <Spinner className="size-6" />
                    <AlertDialogTitle className="font-normal text-muted-foreground">
                        {t('auth.idle.checking')}
                    </AlertDialogTitle>
                </AlertDialogContent>
            </AlertDialog>
        );

    const answer = state.endsAnyway ? goOn : stayLoggedIn;
    return (
        <AlertDialog key="warning" open onOpenChange={(open) => !open && answer()}>
            <AlertDialogContent initialFocus={() => stay.current}>
                <AlertDialogHeader>
                    <AlertDialogTitle>{t(state.endsAnyway ? 'auth.idle.ending' : 'auth.idle.title')}</AlertDialogTitle>
                    <AlertDialogDescription className="tabular-nums">
                        {t('auth.idle.description', { count: state.secondsLeft })}
                        {state.unsaved && ` ${t('auth.idle.unsaved')}`}
                    </AlertDialogDescription>
                </AlertDialogHeader>
                {/* A screen reader hears the time as the dialog opens, and once more. */}
                <span role="status" className="sr-only">
                    {state.secondsLeft <= REMINDER && t('auth.idle.description', { count: REMINDER })}
                </span>
                <AlertDialogFooter>
                    <AlertDialogAction variant="outline" onClick={logOut}>
                        {t('layout.user_menu.logout')}
                    </AlertDialogAction>
                    <AlertDialogAction ref={stay} onClick={answer}>
                        {t(state.endsAnyway ? 'layout.close' : 'auth.idle.stay')}
                    </AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    );
}
