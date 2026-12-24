<script setup lang="ts">
import { colorClass, isPanelUrl, isSafeUrl, type Action } from '@halogenhq/core';
import { Link, router } from '@inertiajs/vue3';
import Icon from '@/components/icon.vue';
import { Button } from '@/components/patterns/button';
import { cn } from '@/lib/cn';
import { toastErrors } from '@/lib/writes';

// The actions alone, which the caller lays out in its own row, beside a toast's own button. The renderer leaves out an
// action whose URL could run script, as the server refuses it. An action's URL into the panel is an Inertia visit, any
// other a plain link, which opens after `onAction` unless it prevents the click's default. A run passes `run`, which the callback calls once its
// own request is done, since the run's visit would cancel a visit still on its way.
const { actions, panelPath, onAction, onFailure, onClose } = defineProps<{
    actions: Action[];
    panelPath?: string;
    onAction?: (action: Action, event: MouseEvent, run?: () => void) => void;
    // The server failed the action's run and says that it may be tried again.
    onFailure?: (action: Action) => void;
    onClose?: () => void;
}>();

const shown = () => actions.filter((action) => !action.url || isSafeUrl(action.url));

const viewOf = (action: Action) => action.view ?? 'link';

const classOf = (action: Action) => {
    const view = viewOf(action);
    return cn(
        // A link keeps the row's height and reaches the target size beyond its box.
        view === 'link' && 'px-0',
        action.color && colorClass(action.color, view !== 'button' ? 'text' : action.outlined ? 'outline' : 'solid'),
    );
};

const variantOf = (action: Action) => {
    if (viewOf(action) === 'iconButton') return 'ghost';
    if (viewOf(action) === 'link') return 'link';
    return action.color && !action.outlined ? 'default' : 'outline';
};

function picked(action: Action, event: MouseEvent) {
    onAction?.(action, event);
    onClose?.();
}

// The record action's own endpoint authorizes and throttles the run as its button on the record would, and the page
// shows its toast. The notification stays unless it says to close.
function run(action: Action, runUrl: string, event: MouseEvent) {
    const send = () =>
        router.post(
            runUrl,
            {},
            {
                preserveScroll: true,
                onError: toastErrors,
                onHttpException: ({ headers }) => {
                    if (headers['halogen-undo'] === 'kept') onFailure?.(action);
                },
            },
        );
    if (action.close) onClose?.();
    if (onAction) onAction(action, event, send);
    else send();
}

// `Link` runs its own click before one that it is given, which then couldn't prevent the visit.
const beforeVisit = ({ onClick, ...props }: Record<string, unknown>) => ({ ...props, onClickCapture: onClick });

const linkOf = (action: Action, url: string) =>
    action.openUrlInNewTab ? 'new-tab' : panelPath !== undefined && isPanelUrl(url, panelPath) ? 'visit' : 'page';
</script>

<template>
    <template v-for="action in shown()" :key="action.name">
        <Button
            :variant="variantOf(action)"
            :size="viewOf(action) === 'iconButton' ? 'icon-sm' : 'sm'"
            :class="classOf(action)"
            :aria-label="viewOf(action) === 'iconButton' ? action.label : undefined"
            :title="action.tooltip ?? (viewOf(action) === 'iconButton' ? action.label : undefined)"
            @click="(event: MouseEvent) => (action.runUrl ? run(action, action.runUrl, event) : picked(action, event))"
        >
            <template v-if="!action.runUrl && action.url" #render="{ props, children }">
                <a
                    v-if="linkOf(action, action.url) === 'new-tab'"
                    v-bind="props"
                    :href="action.url"
                    target="_blank"
                    rel="noopener noreferrer"
                >
                    <component :is="children" />
                </a>
                <Link v-else-if="linkOf(action, action.url) === 'visit'" v-bind="beforeVisit(props)" :href="action.url">
                    <component :is="children" />
                </Link>
                <a v-else v-bind="props" :href="action.url"><component :is="children" /></a>
            </template>
            <Icon v-if="action.icon" :name="action.icon" />
            <template v-if="viewOf(action) !== 'iconButton'">{{ action.label }}</template>
        </Button>
    </template>
</template>
