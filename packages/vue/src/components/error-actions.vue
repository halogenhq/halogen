<script setup lang="ts">
import PanelLink from '@/components/panel-link.vue';
import { Button } from '@/components/patterns/button';
import { useTranslator } from '@/lib/i18n';

defineProps<{
    // The page's code failed to load.
    loadFailed: boolean;
    // Where a logged-in user goes on.
    back?: { url: string; label: string };
    loginUrl?: string | null;
}>();
const t = useTranslator();
const goesBack = window.history.length > 1;
const goBack = () => window.history.back();
const reload = () => window.location.reload();
</script>

<template>
    <div class="flex flex-wrap gap-2">
        <Button v-if="goesBack" variant="outline" @click="goBack">{{ t('errors.actions.back') }}</Button>
        <Button v-if="loadFailed" @click="reload">{{ t('errors.actions.reload') }}</Button>
        <Button v-else-if="back">
            <template #render="{ props, children }">
                <PanelLink :href="back.url" v-bind="props"><component :is="children" /></PanelLink>
            </template>
            {{ t('errors.actions.go_to', { label: back.label }) }}
        </Button>
        <Button v-else-if="loginUrl">
            <template #render="{ props, children }">
                <a :href="loginUrl" v-bind="props"><component :is="children" /></a>
            </template>
            {{ t('errors.actions.login') }}
        </Button>
    </div>
</template>
