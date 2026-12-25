<script setup lang="ts">
import { MessageSquareTextIcon } from '@lucide/vue';
import { computed } from 'vue';
import { Button } from '@/components/patterns/button';
import { useIsSidePanelOpen } from '@/components/patterns/side-panel';
import { NameTip } from '@/components/patterns/tip';
import { body } from '@/lib/body';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';
import { availableKeys } from '@/lib/use-key-bindings';
import { keysOf, load, toggleAssistant } from './owners';

// The top bar's button, which alone of the assistant loads with a page.
const t = useTranslator();
const panel = usePanel();
const assistant = computed(() => panel.value.assistant);
const isOpen = useIsSidePanelOpen('assistant');
</script>

<template>
    <NameTip
        v-if="assistant"
        :name="t('assistant.open')"
        :keys="availableKeys(keysOf(assistant)) || undefined"
        :container="body"
    >
        <!-- The narrowest screen's bar keeps its room for the link back: the command palette has the assistant. -->
        <template #render="{ props, children }">
            <Button
                variant="ghost"
                size="icon-sm"
                class="pointer-coarse:max-xs:hidden"
                :aria-expanded="isOpen"
                v-bind="props"
                @click="toggleAssistant"
                @pointerdown="() => void load()"
                @focus="() => void load()"
            >
                <component :is="children" />
            </Button>
        </template>
        <MessageSquareTextIcon aria-hidden="true" />
    </NameTip>
</template>
