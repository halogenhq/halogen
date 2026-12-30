<script setup lang="ts">
import { isScene, scenePage, type Scene } from '@halogenhq/conformance/scene';
import type { EntryAction } from '@halogenhq/core';
import { computed } from 'vue';
import { ActionTrigger } from '@/components/actions/action-trigger';
import InfolistRenderer from '@/components/infolist-renderer.vue';
import { RenderHook } from '@/components/render-hook';
import { NavUser } from '@/components/shell/nav-user';
import { TenantMenu } from '@/components/shell/tenant-menu';
import PartSuspense from '@/components/suspense.vue';
import { SidebarProvider } from '@/components/ui/sidebar';
import { Widgets } from '@/components/widgets/widget';
import ActionSceneView from './action-scene.vue';
import CustomPageSceneView from './custom-page-scene.vue';
import FormSceneView from './form-scene.vue';
import ListSceneView from './list-scene.vue';
import OpenedScene from './opened-scene.vue';
import PageSceneView from './page-scene.vue';
import ToastsSceneView from './toasts-scene.vue';

// A scene of `@halogenhq/conformance`, drawn with the components that the panel's pages draw it with, on a page of the
// panel without a server.
const { scene } = defineProps<{ scene: Scene }>();
const press = computed(() => ('props' in scene ? scene.props?.press : undefined));
const action = computed(() => (isScene(scene, 'action') ? scene : null));
const customPage = computed(() => (isScene(scene, 'customPage') ? scene : null));
const form = computed(() => (isScene(scene, 'form') ? scene : null));
const infolist = computed(() => (isScene(scene, 'infolist') ? scene : null));
const list = computed(() => (isScene(scene, 'list') ? scene : null));
const menu = computed(() => (isScene(scene, 'menu') ? scene : null));
const renderHook = computed(() => (isScene(scene, 'renderHook') ? scene : null));
const toasts = computed(() => (isScene(scene, 'notification') ? scene : null));
const widgets = computed(() => (isScene(scene, 'widgets') ? scene : null));

// Drawn as the View page draws an entry's or a section's action, with no server to run it on.
const shown = ({ action, state }: EntryAction, view: 'button' | 'iconButton' | 'link') =>
    state && { action, state, view, running: false };
</script>

<template>
    <component :is="press ? OpenedScene : 'div'" v-bind="press ? { press } : { class: 'contents' }">
        <ToastsSceneView v-if="toasts" :toasts="toasts.toasts" />
        <SidebarProvider v-else-if="menu">
            <component :is="menu.menu === 'user' ? NavUser : TenantMenu" placement="topbar" />
        </SidebarProvider>
        <ActionSceneView v-else-if="action" :scene="action" />
        <FormSceneView v-else-if="form" :scene="form" />
        <InfolistRenderer
            v-else-if="infolist"
            :infolist="infolist.infolist"
            :record="infolist.record"
            :entry-urls="infolist.props?.entryUrls ?? {}"
        >
            <template #suffixAction="entry">
                <ActionTrigger v-if="entry.state" v-bind="shown(entry, entry.action.icon ? 'iconButton' : 'link')!" />
            </template>
            <template #headerAction="entry">
                <ActionTrigger v-if="entry.state" v-bind="shown(entry, 'button')!" />
            </template>
        </InfolistRenderer>
        <ListSceneView v-else-if="list" :scene="list" />
        <Widgets v-else-if="widgets" :widgets="widgets.widgets" />
        <RenderHook v-else-if="renderHook" :hook="renderHook.hook" />
        <CustomPageSceneView v-else-if="customPage" :page="customPage.page" />
        <PartSuspense v-else><PageSceneView :component="scenePage(scene).component" /></PartSuspense>
    </component>
</template>
