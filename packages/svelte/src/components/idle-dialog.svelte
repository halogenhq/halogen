<script module lang="ts">
    // WCAG 2.2.1 gives a user 20 seconds to answer.
    const REMINDER = 20;

    // Over the whole window, on a phone too, and at once.
    const COVER =
        'inset-0! h-dvh max-h-none! max-w-none! translate-none! place-content-center justify-items-center rounded-none! bg-background ring-0 data-open:animate-none';
</script>

<script lang="ts">
    import { followIdle, getIdleState, goOn, logOut, stayLoggedIn, subscribeToIdleState } from '@halogenhq/core/idle';
    import { AlertDialogAction, AlertDialogContent } from '@/components/patterns/alert-dialog';
    import Spinner from '@/components/patterns/spinner.svelte';
    import {
        AlertDialog,
        AlertDialogDescription,
        AlertDialogFooter,
        AlertDialogHeader,
        AlertDialogTitle,
    } from '@/components/ui/alert-dialog';
    import { body } from '@/lib/body';
    import { useTranslator } from '@/lib/i18n';
    import { useSnapshot } from '@/lib/use-snapshot.svelte';

    // Follows the user's activity for as long as it is mounted.
    const idle = useSnapshot({ subscribe: subscribeToIdleState, getSnapshot: getIdleState }, (shown) => shown);
    const state = $derived(idle.current);
    const t = useTranslator();
    const answer = () => (state.phase === 'warning' && state.endsAnyway ? goOn() : stayLoggedIn());
    $effect(() => followIdle());
</script>

{#if state.phase === 'checking'}
    <AlertDialog open container={body}>
        <AlertDialogContent class={COVER}>
            <Spinner class="size-6" />
            <AlertDialogTitle class="font-normal text-muted-foreground">{t('auth.idle.checking')}</AlertDialogTitle>
        </AlertDialogContent>
    </AlertDialog>
{:else if state.phase === 'warning'}
    <AlertDialog bind:open={() => true, (open) => open || answer()} container={body}>
        <AlertDialogContent initialFocus="[data-idle-stay]">
            <AlertDialogHeader>
                <AlertDialogTitle>{t(state.endsAnyway ? 'auth.idle.ending' : 'auth.idle.title')}</AlertDialogTitle>
                <AlertDialogDescription class="tabular-nums">
                    {t('auth.idle.description', { count: state.secondsLeft })}
                    {#if state.unsaved}{t('auth.idle.unsaved')}{/if}
                </AlertDialogDescription>
            </AlertDialogHeader>
            <!-- A screen reader hears the time as the dialog opens, and once more. -->
            <span role="status" class="sr-only">
                {state.secondsLeft <= REMINDER ? t('auth.idle.description', { count: REMINDER }) : ''}
            </span>
            <AlertDialogFooter>
                <AlertDialogAction variant="outline" onclick={logOut}>{t('layout.user_menu.logout')}</AlertDialogAction>
                <AlertDialogAction data-idle-stay="" onclick={answer}>
                    {t(state.endsAnyway ? 'layout.close' : 'auth.idle.stay')}
                </AlertDialogAction>
            </AlertDialogFooter>
        </AlertDialogContent>
    </AlertDialog>
{/if}
