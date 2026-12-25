<script setup lang="ts">
import { layoutSlot, type Component, type CustomLayout } from '@halogenhq/core';
import { registeredElement } from '@halogenhq/core/registry';
import { computed, markRaw, type FunctionalComponent } from 'vue';
import AfterModuleOf from '@/components/after-module-of.vue';
import HostBoundary from '@/components/host-boundary.vue';
import HostComponent from '@/components/host-component.vue';
import HostElement from '@/components/host-element.vue';
import { useIsHydrated } from '@/lib/use-hydrated';

// A host's layout, whose asset module registers its component. The slot draws each of its `components`, which a
// component gets as the components of its `slots`, and a custom element in its light DOM under the slots that its
// `slotNames` names.
const { component, components } = defineProps<{ component: CustomLayout; components: Component[] }>();
const slots = defineSlots<{ child: (scope: { child: Component }) => unknown }>();
const isHydrated = useIsHydrated();
const names = computed(() => components.map((_, index) => layoutSlot(index)));

// One for each place, so that a render keeps what a child holds.
const children: FunctionalComponent[] = [];
const childAt = (index: number) =>
    (children[index] ??= markRaw(
        () => (index < components.length ? slots.child({ child: components[index] }) : null) as never,
    ));
const given = computed(() => ({
    component,
    props: component.props,
    slots: names.value.map((_, index) => childAt(index)),
}));
</script>

<template>
    <HostBoundary v-if="isHydrated && registeredElement(component.component)" :name="component.component">
        <AfterModuleOf :name="component.component">
            <HostElement :name="component.component" :props="{ component, props: component.props, slotNames: names }">
                <div v-for="(name, index) in names" :key="name" v-bind="{ slot: name }" class="min-w-0">
                    <slot name="child" :child="components[index]" />
                </div>
            </HostElement>
        </AfterModuleOf>
    </HostBoundary>
    <HostComponent v-else :name="component.component" :props="given" />
</template>
