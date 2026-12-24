<script setup lang="ts">
import type { ScreensShowProps, ScreenView as View } from '@halogenhq/core';
import { Link, router, usePage } from '@inertiajs/vue3';
import { computed, ref } from 'vue';
import { Button } from '@/components/patterns/button';
import { useHeldSidePanel } from '@/components/patterns/side-panel';
import ScreenView from '@/components/screens/screen-view.vue';
import {
    Card,
    CardAction,
    CardContent,
    CardDescription,
    CardFooter,
    CardHeader,
    CardTitle,
} from '@/components/ui/card';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';
import { useIsBelow } from '@/lib/use-breakpoint';
import { toastErrors } from '@/lib/writes';

// A screen in the conversation, at the conversation's width, which **Open as a page** gives the whole page. Saving names
// the call, whose screen the server reads, and opens the saved one, behind a panel that lies over the page. While the
// page beside the panel shows it, opened or saved, the answer keeps its title alone. On the page of a screen that the
// user saved, **Replace** gives it this one's parts.
const { view, conversation, toolCall } = defineProps<{ view: View; conversation: string; toolCall: string }>();

const t = useTranslator();
const panel = usePanel();
const { hold, release } = useHeldSidePanel();
const overPage = useIsBelow(() => panel.value.sidebar?.breakpoint ?? 'lg');
const page = usePage<Partial<ScreensShowProps>>();
const screensUrl = computed(() => panel.value.assistant?.screensUrl);
const onScreen = computed(() => page.component === 'Halogen/Screens/Show');
const replaces = computed(() => (onScreen.value && page.props.saved?.isOwn ? page.props.saved : undefined));
const state = ref<'idle' | 'busy' | 'saved' | 'replaced'>('idle');
const savedUrl = ref<string>();
const source = computed(() => ({ conversationId: conversation, toolCallId: toolCall }));
const shown = computed(
    () =>
        !overPage.value &&
        onScreen.value &&
        ((page.props.source?.conversationId === conversation && page.props.source.toolCallId === toolCall) ||
            page.url === savedUrl.value),
);

const writing = (done: 'saved' | 'replaced') => ({
    onStart: () => {
        hold();
        state.value = 'busy';
    },
    onSuccess: (next: { url: string }) => {
        state.value = done;
        if (done === 'saved') savedUrl.value = next.url;
    },
    onError: toastErrors,
    onFinish: () => {
        release();
        if (state.value === 'busy') state.value = 'idle';
    },
});
const save = (url: string) => router.post(url, { source: source.value }, writing('saved'));
const replace = (url: string) =>
    router.patch(url, { source: source.value }, { ...writing('replaced'), preserveScroll: true });
</script>

<template>
    <section :aria-label="view.title" class="p-px">
        <Card v-if="shown" size="sm">
            <CardHeader>
                <CardTitle>
                    <h4>{{ view.title }}</h4>
                </CardTitle>
            </CardHeader>
        </Card>
        <Card v-else size="sm" class="gap-0 py-0">
            <CardHeader class="px-4 py-2">
                <CardTitle class="self-center">
                    <h4>{{ view.title }}</h4>
                </CardTitle>
                <CardAction v-if="view.url" :class="cn('-me-1.5 self-center', !view.description && 'row-span-1')">
                    <Button variant="ghost" size="sm">
                        <template #render="{ props, children }">
                            <Link v-bind="props" :href="view.url"><component :is="children" /></Link>
                        </template>
                        {{ t('assistant.screen.open') }}
                    </Button>
                </CardAction>
                <CardDescription v-if="view.description">{{ view.description }}</CardDescription>
            </CardHeader>
            <CardContent class="min-w-0 px-0">
                <ScreenView :view="view" place="answer" />
            </CardContent>
            <CardFooter v-if="screensUrl" class="flex-wrap gap-2 px-4">
                <Button
                    variant="outline"
                    size="sm"
                    :disabled="state !== 'idle'"
                    :aria-busy="state === 'busy' || undefined"
                    @click="() => save(screensUrl!)"
                >
                    {{ t(state === 'saved' ? 'screens.saved' : 'screens.save') }}
                </Button>
                <Button
                    v-if="replaces"
                    variant="outline"
                    size="sm"
                    :disabled="state !== 'idle'"
                    @click="() => replace(replaces!.url)"
                >
                    {{ t('screens.replace', { title: replaces.title }) }}
                </Button>
            </CardFooter>
        </Card>
    </section>
</template>
