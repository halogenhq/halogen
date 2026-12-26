<script setup lang="ts">
import { HistoryIcon } from '@lucide/vue';
import { ref } from 'vue';
import { Button } from '@/components/patterns/button';
import { NameTip } from '@/components/patterns/tip';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { useTranslator } from '@/lib/i18n';
import { useIsBelow } from '@/lib/use-breakpoint';
import ConversationList from './conversation-list.vue';

// The user's conversations, read anew each time that the button opens them.
const { conversationsUrl, current, focusComposer } = defineProps<{
    conversationsUrl: string;
    // The ID of the one that shows.
    current?: string;
    focusComposer: () => void;
}>();
const emit = defineEmits<{
    open: [id: string];
    // The one that shows was deleted.
    deleted: [];
}>();
const t = useTranslator();
const phone = useIsBelow('sm');
const open = ref(false);

function choose(id: string) {
    // A phone's keyboard would cover the conversation.
    if (!phone.value) focusComposer();
    open.value = false;
    if (id !== current) emit('open', id);
}
</script>

<template>
    <Popover v-model:open="open" :presentation="phone ? 'sheet' : 'popover'">
        <NameTip :name="t('assistant.history.title')">
            <template #render="{ props, children }">
                <PopoverTrigger v-bind="props">
                    <template #render="trigger">
                        <Button variant="ghost" size="icon-sm" v-bind="trigger.props">
                            <component :is="trigger.children" />
                        </Button>
                    </template>
                    <component :is="children" />
                </PopoverTrigger>
            </template>
            <HistoryIcon aria-hidden="true" />
        </NameTip>
        <PopoverContent
            align="end"
            :aria-label="t('assistant.history.title')"
            class="responsive-dialog w-80 max-w-(--available-width) p-1.5"
        >
            <ConversationList
                :conversations-url="conversationsUrl"
                :current="current"
                @open="choose"
                @deleted="emit('deleted')"
            />
        </PopoverContent>
    </Popover>
</template>
