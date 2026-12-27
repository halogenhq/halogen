<script setup lang="ts">
import type { Dashboard, Widget } from '@halogenhq/core';
import {
    gridWidth,
    menuBeside,
    removeWidget,
    resizeWidget,
    widgetLabel,
    widthChoices,
    type LayoutChange,
} from '@halogenhq/core/dashboard-layout';
import { EllipsisIcon } from '@lucide/vue';
import { announce } from '@ui-sdk/core';
import { computed, ref, shallowRef } from 'vue';
import { Button } from '@/components/patterns/button';
import { NameTip } from '@/components/patterns/tip';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuGroup,
    DropdownMenuItem,
    DropdownMenuLabel,
    DropdownMenuRadioGroup,
    DropdownMenuRadioItem,
    DropdownMenuSeparator,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { elementOf } from '@/lib/element-of';
import { useTranslator } from '@/lib/i18n';
import { useIsBelow } from '@/lib/use-breakpoint';

const { dashboard, widget } = defineProps<{
    dashboard: Dashboard;
    widget: Widget;
    isFirst: boolean;
    isLast: boolean;
}>();
const emit = defineEmits<{ arrange: [change: LayoutChange]; move: [by: 1 | -1] }>();
const t = useTranslator();
const phone = useIsBelow('sm');
const label = computed(() => widgetLabel(widget));
const trigger = shallowRef<HTMLElement | null>(null);
const width = ref(0);
const widths = computed(() => widthChoices(dashboard.columns, widget, width.value, t));
// What takes the focus as the menu closes, once the widget has left with its menu.
let next: HTMLElement | null = null;

function resize(chosen: unknown) {
    const choice = widths.value.choices.find(({ value }) => value === chosen);
    if (!choice) return;
    emit('arrange', resizeWidget(widget.name, choice.span));
    announce(t('widgets.layout.resized', { label: label.value, width: choice.label }));
}
function remove() {
    next = menuBeside(trigger.value);
    emit('arrange', removeWidget(widget.name));
    announce(t('widgets.layout.removed', { label: label.value }));
}
</script>

<template>
    <DropdownMenu
        :presentation="phone ? 'sheet' : 'popover'"
        @open-change="(open: boolean) => open && (width = gridWidth(trigger))"
    >
        <NameTip :name="t('widgets.layout.menu', { label })">
            <template #render="{ props, children }">
                <DropdownMenuTrigger
                    v-bind="props"
                    :ref="(drawn) => (trigger = elementOf(drawn as never))"
                    data-widget-menu=""
                >
                    <template #render="menu">
                        <Button v-bind="menu.props" variant="ghost" size="icon-sm">
                            <component :is="menu.children" />
                        </Button>
                    </template>
                    <component :is="children" />
                </DropdownMenuTrigger>
            </template>
            <EllipsisIcon aria-hidden="true" />
        </NameTip>
        <DropdownMenuContent
            align="end"
            class="responsive-dialog data-[presentation=popover]:w-44"
            :final-focus="() => next ?? trigger"
        >
            <template v-if="widths.choices.length > 0">
                <DropdownMenuGroup>
                    <DropdownMenuLabel>{{ t('widgets.layout.width') }}</DropdownMenuLabel>
                    <DropdownMenuRadioGroup :value="widths.value" @update:value="resize">
                        <DropdownMenuRadioItem
                            v-for="choice in widths.choices"
                            :key="choice.value"
                            :value="choice.value"
                            close-on-select
                        >
                            {{ choice.label }}
                        </DropdownMenuRadioItem>
                    </DropdownMenuRadioGroup>
                </DropdownMenuGroup>
                <DropdownMenuSeparator />
            </template>
            <DropdownMenuItem :disabled="isFirst" @select="emit('move', -1)">
                {{ t('widgets.layout.move_earlier') }}
            </DropdownMenuItem>
            <DropdownMenuItem :disabled="isLast" @select="emit('move', 1)">
                {{ t('widgets.layout.move_later') }}
            </DropdownMenuItem>
            <DropdownMenuSeparator />
            <DropdownMenuItem @select="remove">{{ t('widgets.layout.remove') }}</DropdownMenuItem>
        </DropdownMenuContent>
    </DropdownMenu>
</template>
