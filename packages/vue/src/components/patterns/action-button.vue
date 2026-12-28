<script lang="ts">
import { type ActionSize, type ActionView, type Color } from '@halogenhq/core';
import { actionButtonLook } from '@halogenhq/core/action-items';
import type { HTMLAttributes } from 'vue';

export interface ActionButtonProps {
    // How the action shows: a button, a link, its icon alone or a badge.
    view?: ActionView;
    size?: ActionSize;
    // The schema colour, which fills a button and colours the text of the other views.
    color?: Color;
    // Whether a coloured button keeps the neutral surface and draws its colour as an outline.
    outlined?: boolean;
    // Whether it is one of a joined group's buttons, whose seams take the group's neutral outline.
    joined?: boolean;
    // Whether it sits in a line of text, as a record's card or an entry's suffix, whose height it keeps.
    inline?: boolean;
    // Whether it sits in a field's hint, whose line of text a link joins as a link.
    hint?: boolean;
    class?: HTMLAttributes['class'];
}
</script>

<script setup lang="ts">
import { computed } from 'vue';
import { Button } from '@/components/patterns/button';
import { useTranslator } from '@/lib/i18n';
import { cn } from '@/lib/cn';

// An action's trigger as a button, as the panel draws every action that isn't a menu item: its view, size and schema
// colour through the colour map's roles, its frozen CSS hooks, and its pending state worded in the panel's language.
const {
    view = 'button',
    size = 'sm',
    color,
    outlined = false,
    joined = false,
    inline = false,
    hint = false,
    class: className,
} = defineProps<ActionButtonProps>();
const t = useTranslator();
const style = computed(() => actionButtonLook(view, size, color, outlined, { joined, inline, hint }));
</script>

<template>
    <Button
        v-bind="style"
        :pending-announcement="t('controls.pending')"
        :class="cn('data-disabled:cursor-not-allowed data-disabled:opacity-50', className)"
    >
        <template v-for="(_, slot) in $slots" #[slot]="scope">
            <slot :name="slot" v-bind="scope ?? {}" />
        </template>
    </Button>
</template>
