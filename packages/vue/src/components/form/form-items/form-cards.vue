<script setup lang="ts">
import type { Component } from '@halogenhq/core';
import { isCardHidden } from '@halogenhq/core/form-layout';
import { CARD_WIDTH, isSectionCard, pageCards } from '@halogenhq/core/page-cards';
import { computed } from 'vue';
import type { FormContext } from '@/components/form/form-field';
import { GridLayout } from '@/components/fields/grid';
import { ASIDE_COLUMN, CARD_COLUMN, InCard, useInCard } from '@/components/patterns/section';
import { Separator } from '@/components/ui/separator';
import { cn } from '@/lib/cn';
import { useFormSelector } from '@/lib/use-form-store';
import FormItems from './items.vue';
import PageCard from './page-card.vue';

// Core's `pageCards`: a component that draws its own card shows as it is, and each run of the others sits in a card of
// its own, where a section is drawn flat. In a card that holds the whole form, a line parts them. Where the sections have
// their titles beside that card, what is no section stands in its column.
const { components, context } = defineProps<{ components: Component[]; context: FormContext }>();
const { store } = context;
const cards = computed(() => pageCards(components, context.operation));
const nested = computed(() => ({ ...context, nested: true }));
const inCard = useInCard();
const empty = useFormSelector(store, (_, shown) =>
    cards.value.map((card) => isCardHidden(card, shown, context.operation)),
);
const first = computed(() => empty.value.indexOf(false));
</script>

<template>
    <template v-for="(card, index) in cards" :key="index">
        <div
            v-if="inCard && index > first && !empty[index]"
            :class="cn('col-span-full', inCard === 'beside' && ASIDE_COLUMN)"
        >
            <Separator />
        </div>
        <div
            v-if="inCard === 'beside' && card.framed && !isSectionCard(card)"
            :class="cn('col-span-full min-w-0', CARD_COLUMN)"
        >
            <InCard :value="true">
                <GridLayout :columns="context.columns">
                    <FormItems
                        :components="card.components"
                        :columns="context.columns"
                        fallback="full"
                        :context="context"
                    />
                </GridLayout>
            </InCard>
        </div>
        <FormItems
            v-else-if="card.framed"
            :components="card.components"
            :columns="context.columns"
            fallback="full"
            :context="context"
            :item-class="card.fills || inCard === 'beside' ? undefined : CARD_WIDTH"
        />
        <PageCard v-else :card="card" :hidden="empty[index]" :context="nested" />
    </template>
</template>
