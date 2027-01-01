<script lang="ts">
import { lazyPart } from '@/lib/lazy';

// A form without merge tags, such as the login form, loads no menu.
const MergeTagsMenu = lazyPart(() => import('@/components/fields/merge-tags-menu.vue'));
</script>

<script setup lang="ts">
import type { MergeTag, TextInput } from '@halogenhq/core';
import type { currencyAffix } from '@halogenhq/core/number-input';
import { CopyIcon, EyeIcon, EyeOffIcon } from '@lucide/vue';
import { PasswordInputToggle } from '@ui-sdk/vue/password-input';
import { computed } from 'vue';
import { InsideLabel } from '@/components/fields/field-label';
import { AffixActions } from '@/components/fields/form-actions';
import Icon from '@/components/icon.vue';
import PartSuspense from '@/components/suspense.vue';
import { InputGroupAddon, InputGroupButton, InputGroupText } from '@/components/ui/input-group';
import { Skeleton } from '@/components/ui/skeleton';
import { copyText } from '@/lib/clipboard';
import { useTranslator } from '@/lib/i18n';

const { component, symbol, copied, tags } = defineProps<{
    component: TextInput;
    id: string;
    labelInside: boolean;
    symbol?: ReturnType<typeof currencyAffix>;
    // The text that the copy button takes.
    copied?: string;
    // The merge tags that the input offers.
    tags?: MergeTag[];
}>();
const t = useTranslator();
const prefix = computed(() => (symbol?.side === 'start' ? symbol.symbol : component.prefix));
const suffix = computed(() => (symbol?.side === 'end' ? symbol.symbol : component.suffix));
const revealable = computed(() => component.type === 'password' && component.revealable);
</script>

<template>
    <InsideLabel v-if="labelInside" :id="id" :label="component.label" />
    <InputGroupAddon v-if="prefix || component.prefixIcon" align="inline-start">
        <InputGroupText v-if="prefix"><bdi>{{ prefix }}</bdi></InputGroupText>
        <Icon v-if="component.prefixIcon" :name="component.prefixIcon" aria-hidden="true" />
    </InputGroupAddon>
    <AffixActions :actions="component.prefixActions" align="inline-start" />
    <InputGroupAddon v-if="suffix || component.suffixIcon || revealable || copied || tags" align="inline-end">
        <Icon v-if="component.suffixIcon" :name="component.suffixIcon" aria-hidden="true" />
        <InputGroupText v-if="suffix"><bdi>{{ suffix }}</bdi></InputGroupText>
        <PartSuspense v-if="tags">
            <MergeTagsMenu :input-id="id" :tags="tags" />
            <template #fallback><Skeleton class="size-6" /></template>
        </PartSuspense>
        <InputGroupButton
            v-if="copied"
            size="icon-xs"
            :aria-label="t('table.copy', { label: component.label })"
            @click="copyText(copied, t)"
        >
            <CopyIcon />
        </InputGroupButton>
        <PasswordInputToggle v-if="revealable" :aria-label="t('forms.fields.password.show')">
            <template #render="{ props, children }">
                <InputGroupButton v-bind="props" size="icon-xs"><component :is="children" /></InputGroupButton>
            </template>
            <template #default="{ state }">
                <EyeOffIcon v-if="state.visible" />
                <EyeIcon v-else />
            </template>
        </PasswordInputToggle>
    </InputGroupAddon>
    <AffixActions :actions="component.suffixActions" align="inline-end" />
</template>
