<script lang="ts">
import type { VNode } from 'vue';
import { createToaster } from '@/components/ui/toast';

// It keeps a toast until a region shows it, so a toast added while the `Toaster` still loads shows once it mounts.
export const toaster = createToaster<VNode | string>();
</script>

<script setup lang="ts">
import {
    colorClass,
    isWindowBottomCovered,
    subscribeToWindowBottom,
    toastPlacement,
    toastTranslator,
    type Status,
} from '@halogenhq/core';
import { requestIdParts } from '@halogenhq/core/error-page';
import { CircleCheckIcon, InfoIcon, LoaderCircleIcon, OctagonXIcon, TriangleAlertIcon } from '@lucide/vue';
import { computed } from 'vue';
import ErrorText from '@/components/error-text.vue';
import { FollowedRun } from '@/components/queued-runs';
import {
    Toast,
    ToastAction,
    ToastClose,
    ToastContent,
    ToastDescription,
    ToastRegion,
    ToastTitle,
} from '@/components/ui/toast';
import { cn } from '@/lib/cn';
import type { ToastData } from '@/lib/toast';
import { useIsBelow } from '@/lib/use-breakpoint';
import { useSnapshot } from '@/lib/use-snapshot';

const statuses: Record<Status, typeof InfoIcon> = {
    success: CircleCheckIcon,
    warning: TriangleAlertIcon,
    danger: OctagonXIcon,
    info: InfoIcon,
};

/*
 * The registry's region sits at the bottom end and its toasts rise from there. The region moves to the panel's place,
 * above a form's sticky actions (`--toast-offset-bottom`) and beside a side panel (`--side-panel-inset`), and on the
 * top edge its toasts drop from it instead.
 */
const REGION =
    'bottom-(--toast-offset-bottom) z-50 sm:max-w-(--toast-max-width) data-[side=top]:top-4 data-[side=top]:bottom-auto sm:data-[align=end]:end-(--toast-offset-end) sm:data-[align=end]:start-auto sm:data-[align=start]:start-4 sm:data-[align=start]:end-auto sm:data-[align=center]:start-0 sm:data-[align=center]:end-(--side-panel-inset) sm:data-[align=center]:mx-auto';
const TOP = 'end-0 toast-top';

// The notification's actions and the renderer's own button, such as Retry, share one row under the body, and the close
// button keeps the top end, which a persistent toast needs.
const t = toastTranslator();
const phone = useIsBelow('sm');
const covered = useSnapshot({ subscribe: subscribeToWindowBottom, getSnapshot: isWindowBottomCovered }, (is) => is);
const placement = computed(() => toastPlacement(undefined, { phone: phone.value, covered: covered.value }));

const dataOf = (item: { data?: unknown }) => item.data as ToastData;
</script>

<template>
    <ToastRegion
        :toaster="toaster"
        :side="placement.side"
        :align="placement.align"
        :class="REGION"
        :aria-label="t('notifications.heading')"
        :pending-announcement="t('controls.pending')"
    >
        <template #default="{ toast: item }">
            <Toast
                :data-halogen-toast="dataOf(item).status"
                :data-halogen-color="dataOf(item).color"
                :class="cn(TOP, dataOf(item).color && colorClass(dataOf(item).color!, 'floating'))"
            >
                <ToastContent class="items-start">
                    <span
                        data-slot="toast-icon"
                        :class="
                            cn(
                                'mt-0.5 shrink-0 [&_svg]:size-4',
                                dataOf(item).run
                                    ? 'text-muted-foreground'
                                    : colorClass(
                                          dataOf(item).iconColor ?? dataOf(item).status,
                                          dataOf(item).iconColor ? 'text' : 'solidText',
                                      ),
                            )
                        "
                    >
                        <LoaderCircleIcon v-if="dataOf(item).run" aria-hidden="true" class="animate-spin" />
                        <component :is="dataOf(item).icon ?? statuses[dataOf(item).status]" v-else aria-hidden="true" />
                    </span>
                    <div class="flex min-w-0 flex-1 flex-col gap-1">
                        <ToastTitle class="font-semibold" />
                        <FollowedRun v-if="dataOf(item).run" :id="dataOf(item).run!" :t="t" />
                        <!-- The muted gray loses 4.5:1 against a tinted background. -->
                        <ToastDescription v-else :class="cn(dataOf(item).color && 'text-foreground/80')" />
                        <p v-if="dataOf(item).requestId" class="text-xs text-muted-foreground">
                            <ErrorText :parts="requestIdParts(t, dataOf(item).requestId!)" />
                        </p>
                        <div class="mt-1 flex flex-wrap items-center gap-x-4 gap-y-1 empty:hidden">
                            <component :is="dataOf(item).actions" v-if="dataOf(item).actions" />
                            <ToastAction />
                        </div>
                    </div>
                    <!-- Its margin takes back what it is taller than the title's line, so it centres on it. -->
                    <ToastClose :aria-label="t('layout.close')" class="-my-1" />
                </ToastContent>
            </Toast>
        </template>
    </ToastRegion>
</template>
