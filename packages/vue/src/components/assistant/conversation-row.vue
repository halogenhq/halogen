<script setup lang="ts">
import type { Conversation } from '@halogenhq/core';
import { formatDate } from '@halogenhq/core/formatted-date';
import { EllipsisIcon } from '@lucide/vue';
import { computed } from 'vue';
import { Button } from '@/components/patterns/button';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuGroup,
    DropdownMenuItem,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { useFormattingLocale, useTimeZone } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';

const { conversation, isCurrent } = defineProps<{ conversation: Conversation; isCurrent: boolean }>();
const emit = defineEmits<{ open: []; rename: []; delete: [] }>();
const t = useTranslator();
const locale = useFormattingLocale();
const timeZone = useTimeZone();
const used = computed(() =>
    formatDate(conversation.lastMessageAt, { format: 'since', locale: locale.value, timeZone: timeZone.value }),
);
</script>

<template>
    <li data-item="" class="flex items-center gap-0.5">
        <Button
            variant="ghost"
            :aria-current="isCurrent || undefined"
            class="h-auto min-w-0 flex-1 flex-col items-start gap-0 px-2 py-1.5 text-start font-normal whitespace-normal aria-[current=true]:bg-muted"
            @click="emit('open')"
        >
            <span class="line-clamp-2 wrap-anywhere">{{ conversation.title }}</span>
            <span v-if="conversation.status" class="text-xs text-muted-foreground">
                {{ t(conversation.status === 'running' ? 'assistant.state.working' : 'assistant.state.waiting') }}
            </span>
            <time v-else-if="used" :datetime="used.machine" :title="used.full" class="text-xs text-muted-foreground">{{
                used.text
            }}</time>
        </Button>
        <DropdownMenu>
            <DropdownMenuTrigger>
                <template #render="{ props, children }">
                    <Button
                        variant="ghost"
                        size="icon-sm"
                        :aria-label="t('table.actions.open_for', { title: conversation.title })"
                        v-bind="props"
                    >
                        <component :is="children" />
                    </Button>
                </template>
                <EllipsisIcon aria-hidden="true" />
            </DropdownMenuTrigger>
            <DropdownMenuContent align="end" class="w-auto min-w-40">
                <DropdownMenuGroup>
                    <DropdownMenuItem @click="emit('rename')">{{ t('screens.rename') }}</DropdownMenuItem>
                    <DropdownMenuItem variant="destructive" @click="emit('delete')">
                        {{ t('actions.delete') }}
                    </DropdownMenuItem>
                </DropdownMenuGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    </li>
</template>
