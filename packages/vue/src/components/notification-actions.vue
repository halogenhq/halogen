<script setup lang="ts">
import { colorClass, isPanelUrl, isSafeUrl, type Action } from '@halogenhq/core';
import { Link, router } from '@inertiajs/vue3';
import { Button } from '@ui-sdk/vue/button';
import Icon from '@/components/icon.vue';
import { buttonVariants } from '@/components/ui/button.vue';
import { cn } from '@/lib/cn';
import { toastErrors } from '@/lib/writes';

// The actions alone, which the caller lays out in its own row, beside a toast's own button. A toast shows them in its
// own region, so they are UI SDK's buttons in the panel's styles. The renderer leaves out an action whose URL could run
// script, as the server refuses it. An action's URL into the panel is an Inertia visit, any other a plain link, which
// opens after `onAction` unless it prevents the click's default. A run passes `run`, which the callback calls once its
// own request is done, since the run's visit would cancel a visit still on its way.
const { actions, panelPath, onAction, onClose } = defineProps<{
    actions: Action[];
    panelPath?: string;
    onAction?: (action: Action, event: MouseEvent, run?: () => void) => void;
    onClose?: () => void;
}>();

const shown = () => actions.filter((action) => !action.url || isSafeUrl(action.url));

const viewOf = (action: Action) => action.view ?? 'link';

const classOf = (action: Action) => {
    const view = viewOf(action);
    return cn(
        buttonVariants({
            variant: view === 'iconButton' ? 'ghost' : view === 'link' ? 'link' : 'outline',
            size: view === 'iconButton' ? 'icon-sm' : 'sm',
        }),
        // A link keeps the text's start and the row's height, and reaches the target size beyond its box.
        view === 'link' && 'relative px-0 hit-area',
        view === 'link' && !action.color && 'text-primary-text link-underline',
        view !== 'button' && action.color && colorClass(action.color, 'text'),
    );
};

function picked(action: Action, event: MouseEvent) {
    onAction?.(action, event);
    onClose?.();
}

// The record action's own endpoint authorizes and throttles the run as its button on the record would, and the page
// shows its toast. The notification stays unless it says to close.
function run(action: Action, runUrl: string, event: MouseEvent) {
    const send = () => router.post(runUrl, {}, { preserveScroll: true, onError: toastErrors });
    if (action.close) onClose?.();
    if (onAction) onAction(action, event, send);
    else send();
}

const linkOf = (action: Action, url: string) =>
    action.openUrlInNewTab ? 'new-tab' : panelPath && isPanelUrl(url, panelPath) ? 'visit' : 'page';
</script>

<template>
    <template v-for="action in shown()" :key="action.name">
        <Button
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
                <Link v-else-if="linkOf(action, action.url) === 'visit'" v-bind="props" :href="action.url">
                    <component :is="children" />
                </Link>
                <a v-else v-bind="props" :href="action.url"><component :is="children" /></a>
            </template>
            <Icon v-if="action.icon" :name="action.icon" />
            <template v-if="viewOf(action) !== 'iconButton'">{{ action.label }}</template>
        </Button>
    </template>
</template>
