<script setup lang="ts">
import { CARD_WIDTH, type PageCard } from '@halogenhq/core/page-cards';
import { GridLayout } from '@/components/fields/grid';
import type { FormContext } from '@/components/form/form-field';
import { CARD_COLUMN, SectionBody, SectionCard, useInCard } from '@/components/patterns/section';
import { cn } from '@/lib/cn';
import FormItems from './items.vue';

defineProps<{ card: PageCard; hidden: boolean; context: FormContext }>();
const inCard = useInCard();
</script>

<template>
    <div
        :hidden="hidden"
        :class="cn('col-span-full min-w-0', inCard === 'beside' ? CARD_COLUMN : !card.fills && CARD_WIDTH)"
    >
        <SectionCard>
            <SectionBody>
                <GridLayout :columns="context.columns">
                    <FormItems
                        :components="card.components"
                        :columns="context.columns"
                        fallback="full"
                        :context="context"
                    />
                </GridLayout>
            </SectionBody>
        </SectionCard>
    </div>
</template>
