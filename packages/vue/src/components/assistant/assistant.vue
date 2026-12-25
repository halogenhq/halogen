<script setup lang="ts">
import { MessageScrollerProvider } from '@/components/ui/message-scroller';
import AssistantConversation from './assistant-conversation.vue';

// A conversation with the assistant, in the side panel. The newest text stays in view while the user is at the end, and
// what the user sends or answers brings it back there. A run and its finished answer are announced once, never each
// word, and the state line under the last message says that a proposal waits, so the thread's own log says nothing.
// While the run works, a line at the answer's place says so, until the answer shows its own progress. New conversation
// and the user's earlier ones sit in the side panel's header, in `tools`. A button that sends, or that clears the conversation, leaves the page as
// it acts, so the composer takes the focus.
const { tools } = defineProps<{ tools?: HTMLElement | null }>();
const emit = defineEmits<{
    // Gives the composer the focus, from when it shows until it goes.
    composer: [focus: (() => void) | null];
}>();
</script>

<template>
    <MessageScrollerProvider auto-scroll>
        <AssistantConversation :tools="tools" @composer="(focus) => emit('composer', focus)" />
    </MessageScrollerProvider>
</template>
