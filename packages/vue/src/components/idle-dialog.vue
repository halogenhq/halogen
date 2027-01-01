<script lang="ts">
// WCAG 2.2.1 gives a user 20 seconds to answer.
const REMINDER = 20;

// Over the whole window, on a phone too, and at once.
const COVER =
    'inset-0! h-dvh max-h-none! max-w-none! translate-none! place-content-center justify-items-center rounded-none! bg-background ring-0 data-open:animate-none';
</script>

<script setup lang="ts">
import { followIdle, getIdleState, goOn, logOut, stayLoggedIn, subscribeToIdleState } from '@halogenhq/core/idle';
import { onBeforeUnmount, onMounted } from 'vue';
import { AlertDialogAction, AlertDialogContent } from '@/components/patterns/alert-dialog';
import Spinner from '@/components/patterns/spinner.vue';
import {
    AlertDialog,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
} from '@/components/ui/alert-dialog';
import { body } from '@/lib/body';
import { useTranslator } from '@/lib/i18n';
import { useSnapshot } from '@/lib/use-snapshot';

// Follows the user's activity for as long as it is mounted.
const state = useSnapshot({ subscribe: subscribeToIdleState, getSnapshot: getIdleState }, (shown) => shown);
const t = useTranslator();
const answer = () => (state.value.phase === 'warning' && state.value.endsAnyway ? goOn() : stayLoggedIn());

let stop: (() => void) | undefined;
onMounted(() => (stop = followIdle()));
onBeforeUnmount(() => stop?.());
</script>

<template>
    <AlertDialog v-if="state.phase === 'checking'" key="checking" open :container="body">
        <AlertDialogContent :class="COVER">
            <Spinner class="size-6" />
            <AlertDialogTitle class="font-normal text-muted-foreground">{{ t('auth.idle.checking') }}</AlertDialogTitle>
        </AlertDialogContent>
    </AlertDialog>
    <AlertDialog
        v-else-if="state.phase === 'warning'"
        key="warning"
        open
        :container="body"
        @update:open="(open: boolean) => open || answer()"
    >
        <AlertDialogContent initial-focus="[data-idle-stay]">
            <AlertDialogHeader>
                <AlertDialogTitle>{{ t(state.endsAnyway ? 'auth.idle.ending' : 'auth.idle.title') }}</AlertDialogTitle>
                <AlertDialogDescription class="tabular-nums">
                    {{ t('auth.idle.description', { count: state.secondsLeft }) }}
                    <template v-if="state.unsaved">{{ t('auth.idle.unsaved') }}</template>
                </AlertDialogDescription>
            </AlertDialogHeader>
            <!-- A screen reader hears the time as the dialog opens, and once more. -->
            <span role="status" class="sr-only">{{
                state.secondsLeft <= REMINDER ? t('auth.idle.description', { count: REMINDER }) : ''
            }}</span>
            <AlertDialogFooter>
                <AlertDialogAction variant="outline" @click="logOut">{{
                    t('layout.user_menu.logout')
                }}</AlertDialogAction>
                <AlertDialogAction data-idle-stay="" @click="answer">{{
                    t(state.endsAnyway ? 'layout.close' : 'auth.idle.stay')
                }}</AlertDialogAction>
            </AlertDialogFooter>
        </AlertDialogContent>
    </AlertDialog>
</template>
