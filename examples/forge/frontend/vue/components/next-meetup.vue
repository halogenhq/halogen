<script setup lang="ts">
import type { CustomWidgetProps } from '@halogenhq/core';
import { formatDate } from '@halogenhq/core/formatted-date';
import { StatusBadge, useFormattingLocale, useTimeZone } from '@halogenhq/vue';
import { Link } from '@inertiajs/vue3';
import { computed } from 'vue';
import type { NextMeetupData } from '../../../schemas/next-meetup.schema';
import PlaceLink from './place-link.vue';

const { props } = defineProps<CustomWidgetProps<NextMeetupData>>();
const locale = useFormattingLocale();
const timeZone = useTimeZone();
const startsAt = computed(
    () =>
        props.startsAt &&
        formatDate(props.startsAt, { format: 'dateTime', locale: locale.value, timeZone: timeZone.value }),
);
</script>

<template>
    <p v-if="!props.title" class="text-sm text-muted-foreground">{{ props.words.none }}</p>
    <div v-else class="@container text-sm" data-next-meetup="">
        <div class="grid grid-cols-2 items-start gap-x-6 gap-y-4 @3xl:grid-cols-[minmax(0,1.4fr)_1fr_1fr_auto]">
            <div class="col-span-full flex flex-wrap items-center gap-x-3 gap-y-1 @3xl:col-span-1 @3xl:self-center">
                <p class="font-medium">{{ props.title }}</p>
                <StatusBadge :color="props.venue ? 'info' : 'gray'">
                    {{ props.venue ? props.words.inPerson : props.words.online }}
                </StatusBadge>
            </div>
            <dl class="flex min-w-0 flex-col gap-0.5">
                <dt class="text-xs text-muted-foreground">{{ props.words.when }}</dt>
                <dd>
                    <time v-if="startsAt" :datetime="startsAt.machine" :title="startsAt.full">{{ startsAt.text }}</time>
                </dd>
            </dl>
            <dl class="flex min-w-0 flex-col gap-0.5">
                <dt class="text-xs text-muted-foreground">{{ props.words.where }}</dt>
                <dd>{{ props.venue ?? props.words.online }}</dd>
            </dl>
            <div class="col-span-full flex flex-col items-start gap-2 pointer-coarse:gap-6 @3xl:col-span-1">
                <PlaceLink v-if="props.location" :location="props.location" :zoom="15" :open-map="props.words.openMap" />
                <Link
                    v-if="props.calendarUrl"
                    :href="props.calendarUrl"
                    class="relative hit-area underline underline-offset-4"
                >
                    {{ props.words.calendar }}
                </Link>
            </div>
        </div>
    </div>
</template>
