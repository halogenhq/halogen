<script setup lang="ts">
import { ChevronDownIcon } from '@lucide/vue';
import { computed, ref, useId, type HTMLAttributes } from 'vue';
import { Button } from '@/components/patterns/button';
import { CardAction, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from '@/components/ui/collapsible';
import { cn } from '@/lib/cn';
import { useInCard, type SectionVariant } from './context';
import SectionBody from './section-body.vue';
import SectionCard from './section-card.vue';
import SectionLayout from './section-layout.vue';

// The title names the section, which is a group that assistive technology announces by it, and the toggle that
// `collapsible` shows in its header, so a collapsible section has one. A collapsed section keeps its content mounted, so
// that its fields still submit.
const {
    title,
    headingLevel = 2,
    description,
    variant = 'card',
    secondary = false,
    aside = false,
    collapsible = false,
    open = undefined,
    defaultOpen = true,
    class: className,
} = defineProps<{
    title?: string;
    // 3 for a section inside another, whose title sits a level down.
    headingLevel?: 2 | 3;
    description?: string;
    variant?: SectionVariant;
    // On the inset surface, as a secondary card's.
    secondary?: boolean;
    // Sets the title on the page, beside the card once the section is wide enough for both and over it before. In a card,
    // or `flat`, the title sits beside the content.
    aside?: boolean;
    collapsible?: boolean;
    open?: boolean;
    defaultOpen?: boolean;
    class?: HTMLAttributes['class'];
}>();
const emit = defineEmits<{ 'update:open': [open: boolean] }>();
const slots = defineSlots<{
    default?: () => unknown;
    icon?: () => unknown;
    title?: () => unknown;
    description?: () => unknown;
    // At the header's end, before a collapsible section's toggle, or under its title where the two have no room.
    actions?: () => unknown;
    // Under the content, such as the section's own save.
    footer?: () => unknown;
}>();

const headingId = useId();
const inCard = useInCard();
const onPage = computed(() => aside && !inCard.value && variant !== 'flat');
const beside = computed(() => inCard.value === 'beside');
// A section that folds keeps its title in the card, which has nothing else to show while it is closed.
const besideHeader = computed(() => beside.value && (collapsible ? '@3xl:col-start-2' : 'px-0'));
const opened = ref(defaultOpen);
const expanded = computed(() => !collapsible || (open ?? opened.value));
const hasTitle = () => !!title || !!slots.title;
const hasDescription = () => !!description || !!slots.description;

function toggle(next: boolean) {
    opened.value = next;
    emit('update:open', next);
}
</script>

<template>
    <Collapsible
        :role="hasTitle() ? 'group' : undefined"
        :aria-labelledby="hasTitle() ? headingId : undefined"
        :open="expanded"
        data-halogen-section=""
        :data-halogen-state="expanded ? 'expanded' : 'collapsed'"
        :class="cn('@container min-w-0', className)"
        @update:open="toggle"
    >
        <SectionLayout :on-page="onPage" :beside="beside" :aside="aside" :variant="variant" :secondary="secondary">
            <CardHeader
                v-if="hasTitle() || hasDescription() || $slots.actions || collapsible"
                :class="cn('gap-y-0', onPage && 'px-0 @3xl:pt-4', besideHeader)"
            >
                <div
                    :class="
                        cn(
                            'flex min-w-0 flex-wrap justify-between gap-x-4 gap-y-2',
                            hasDescription() ? 'items-start' : 'items-center self-center',
                        )
                    "
                >
                    <div class="flex min-w-0 flex-col gap-1">
                        <CardTitle
                            v-if="hasTitle()"
                            :class="cn('font-semibold', variant !== 'flat' && 'group-data-[size=sm]/card:text-base')"
                        >
                            <component
                                :is="headingLevel === 3 ? 'h3' : 'h2'"
                                :id="headingId"
                                class="flex items-center gap-2 [&_svg]:size-4 [&_svg]:shrink-0"
                            >
                                <slot name="icon" />
                                <slot name="title">{{ title }}</slot>
                            </component>
                        </CardTitle>
                        <CardDescription v-if="hasDescription()">
                            <slot name="description">{{ description }}</slot>
                        </CardDescription>
                    </div>
                    <div v-if="$slots.actions" class="flex shrink-0 items-center gap-2"><slot name="actions" /></div>
                </div>
                <CardAction v-if="collapsible" :class="cn('row-span-1', hasDescription() ? '-mt-0.75' : 'self-center')">
                    <CollapsibleTrigger>
                        <template #render="{ props, children }">
                            <Button
                                type="button"
                                variant="ghost"
                                size="icon-sm"
                                :aria-labelledby="headingId"
                                v-bind="props"
                            >
                                <component :is="children" />
                            </Button>
                        </template>
                        <ChevronDownIcon
                            aria-hidden="true"
                            :class="cn('transition-transform', expanded && 'rotate-180')"
                        />
                    </CollapsibleTrigger>
                </CardAction>
            </CardHeader>
            <CollapsibleContent keep-mounted :class="cn('min-w-0', beside && '@3xl:col-start-2')">
                <SectionCard v-if="onPage" :variant="variant" :class="secondary && 'bg-muted'">
                    <SectionBody><slot /></SectionBody>
                    <template v-if="$slots.footer && expanded" #footer><slot name="footer" /></template>
                </SectionCard>
                <SectionBody v-else><slot /></SectionBody>
            </CollapsibleContent>
            <template v-if="$slots.footer && expanded" #footer><slot name="footer" /></template>
        </SectionLayout>
    </Collapsible>
</template>
