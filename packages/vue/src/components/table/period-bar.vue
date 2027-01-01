<script setup lang="ts" generic="View extends CalendarView">
import type { CalendarView } from '@halogenhq/core';
import { steppedDate } from '@halogenhq/core/calendar';
import type { ListParams } from '@halogenhq/core/table';
import { ChevronLeftIcon, ChevronRightIcon } from '@lucide/vue';
import { Button } from '@/components/patterns/button';
import { Segment, Segmented } from '@/components/patterns/segmented';
import { useIsOnCard } from '@/components/table/list-frame';
import { ButtonGroup } from '@/components/ui/button-group';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

// The period that a calendar or a planner shows, the ones beside it and the views.
defineProps<{ title: string; views: View[]; view: View; date: string }>();
const emit = defineEmits<{ visit: [changes: ListParams]; view: [view: View] }>();
const t = useTranslator();
const isOnCard = useIsOnCard();
</script>

<template>
    <div :class="cn('flex flex-wrap items-center gap-x-3 gap-y-2', isOnCard && 'px-4 pb-3')">
        <p aria-live="polite" class="me-auto text-base font-medium first-letter:uppercase">{{ title }}</p>
        <ButtonGroup>
            <Button
                variant="outline"
                size="icon"
                :aria-label="t('table.calendar.previous')"
                @click="emit('visit', { date: steppedDate(view, date, -1) })"
            >
                <ChevronLeftIcon aria-hidden="true" class="rtl:rotate-180" />
            </Button>
            <Button variant="outline" @click="emit('visit', { date: undefined })">
                {{ t('table.calendar.today') }}
            </Button>
            <Button
                variant="outline"
                size="icon"
                :aria-label="t('table.calendar.next')"
                @click="emit('visit', { date: steppedDate(view, date, 1) })"
            >
                <ChevronRightIcon aria-hidden="true" class="rtl:rotate-180" />
            </Button>
        </ButtonGroup>
        <Segmented
            :aria-label="t('table.calendar.view')"
            class="@max-xl/calendar:w-full"
            :value="view"
            @update:value="(next) => emit('view', next as View)"
        >
            <Segment v-for="name in views" :key="name" :value="name" class="@max-xl/calendar:flex-1">
                {{ t(`table.calendar.${name}`) }}
            </Segment>
        </Segmented>
    </div>
</template>
