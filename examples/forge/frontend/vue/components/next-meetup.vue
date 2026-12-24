<script setup lang="ts">
import type { CustomWidgetProps } from '@halogenhq/core';
import { formatDate } from '@halogenhq/core/formatted-date';
import { StatusBadge, useFormattingLocale, useTimeZone } from '@halogenhq/vue';
import { Link } from '@inertiajs/vue3';
import { computed } from 'vue';
import type { NextMeetupData } from '../../../schemas/next-meetup.schema';
import PlaceLink from './place-link.vue';

const { data } = defineProps<CustomWidgetProps<NextMeetupData>>();
const locale = useFormattingLocale();
const timeZone = useTimeZone();
const startsAt = computed(
    () =>
        data.startsAt &&
        formatDate(data.startsAt, { format: 'dateTime', locale: locale.value, timeZone: timeZone.value }),
);
</script>

<template>
    <p v-if="!data.title" class="text-sm text-muted-foreground">{{ data.words.none }}</p>
    <div v-else class="@container text-sm" data-next-meetup="">
        <div class="grid grid-cols-2 items-start gap-x-6 gap-y-4 @3xl:grid-cols-[minmax(0,1.4fr)_1fr_1fr_auto]">
            <div class="col-span-full flex flex-wrap items-center gap-x-3 gap-y-1 @3xl:col-span-1 @3xl:self-center">
                <p class="font-medium">{{ data.title }}</p>
                <StatusBadge :color="data.venue ? 'info' : 'gray'">
                    {{ data.venue ? data.words.inPerson : data.words.online }}
                </StatusBadge>
            </div>
            <dl class="flex min-w-0 flex-col gap-0.5">
                <dt class="text-xs text-muted-foreground">{{ data.words.when }}</dt>
                <dd>
                    <time v-if="startsAt" :datetime="startsAt.machine" :title="startsAt.full">{{ startsAt.text }}</time>
                </dd>
            </dl>
            <dl class="flex min-w-0 flex-col gap-0.5">
                <dt class="text-xs text-muted-foreground">{{ data.words.where }}</dt>
                <dd>{{ data.venue ?? data.words.online }}</dd>
            </dl>
            <div class="col-span-full flex flex-col items-start gap-2 pointer-coarse:gap-6 @3xl:col-span-1">
                <PlaceLink v-if="data.location" :location="data.location" :zoom="15" :open-map="data.words.openMap" />
                <Link
                    v-if="data.calendarUrl"
                    :href="data.calendarUrl"
                    class="relative hit-area underline underline-offset-4"
                >
                    {{ data.words.calendar }}
                </Link>
            </div>
        </div>
    </div>
</template>
