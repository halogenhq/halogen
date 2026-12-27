<script setup lang="ts">
import type { Dashboard, Widget } from '@halogenhq/core';
import { addWidget, widgetLabel } from '@halogenhq/core/dashboard-layout';
import { PlusIcon, RotateCcwIcon } from '@lucide/vue';
import { announce } from '@ui-sdk/core';
import { computed, ref, useTemplateRef } from 'vue';
import ToolButton from './tool-button.vue';
import { useArranging } from './use-arranging';
import ConfirmDialog from '@/components/confirm-dialog.vue';
import type { ButtonSize } from '@/components/patterns/button';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { elementOf } from '@/lib/element-of';
import { useTranslator } from '@/lib/i18n';

const { dashboard } = defineProps<{ dashboard: Dashboard; size: ButtonSize }>();
const t = useTranslator();
const { arrange, reset } = useArranging(() => dashboard);
const asking = ref(false);
const resetButton = useTemplateRef('reset-button');
const layout = computed(() => dashboard.layout!);

function add(widget: Widget) {
    arrange(addWidget(widget.name));
    announce(t('widgets.layout.added', { label: widgetLabel(widget) }));
}
function startOver() {
    reset();
    announce(t('widgets.layout.was_reset'));
}
</script>

<template>
    <ToolButton
        ref="reset-button"
        :name="t('widgets.layout.reset')"
        variant="ghost"
        :size="size"
        :disabled="!layout.customized"
        @click="asking = true"
    >
        <RotateCcwIcon aria-hidden="true" />
    </ToolButton>
    <DropdownMenu>
        <DropdownMenuTrigger>
            <template #render="{ props }">
                <ToolButton
                    v-bind="props"
                    :name="t('widgets.layout.add')"
                    variant="outline"
                    :size="size"
                    :disabled="layout.hidden.length === 0"
                >
                    <PlusIcon aria-hidden="true" />
                </ToolButton>
            </template>
        </DropdownMenuTrigger>
        <DropdownMenuContent align="end" class="w-max max-w-(--available-width)">
            <DropdownMenuItem v-for="widget in layout.hidden" :key="widget.name" @select="add(widget)">
                {{ widgetLabel(widget) }}
            </DropdownMenuItem>
        </DropdownMenuContent>
    </DropdownMenu>
    <ConfirmDialog
        v-model:open="asking"
        :title="t('widgets.layout.reset_title')"
        :description="t('widgets.layout.reset_description')"
        :submit="t('widgets.layout.reset')"
        :final-focus="() => elementOf(resetButton)"
        @confirm="startOver"
    />
</template>
