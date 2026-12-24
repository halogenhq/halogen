<script lang="ts">
import { chunks } from '@/components/actions/action-chunks';
import { lazyPart } from '@/lib/lazy';

const ImportDialog = lazyPart(chunks.import);
const ExportDialog = lazyPart(chunks.export);
</script>

<script setup lang="ts">
import { listUrl, type Action, type Resource } from '@halogenhq/core';
import PartSuspense from '@/components/suspense.vue';
import { usePanel } from '@/lib/panel-context';
import type { ExportSelection } from './resource-actions';

const { resource, base, url, importing, exporting } = defineProps<{
    resource: Resource;
    base: string;
    // A relation manager's own.
    url?: string;
    importing?: { action: Action; open: boolean };
    exporting?: ExportSelection;
}>();
const emit = defineEmits<{ import: [open: boolean]; exported: [] }>();
const panel = usePanel();
</script>

<template>
    <PartSuspense v-if="resource.table.importer && importing">
        <ImportDialog
            :importer="resource.table.importer"
            :url="`${base}/imports`"
            :resource-url="base"
            :slug="resource.slug"
            :label="resource.pluralModelLabel"
            :action="importing.action"
            :open="importing.open"
            @update:open="(open: boolean) => emit('import', open)"
        />
    </PartSuspense>
    <PartSuspense v-if="resource.table.exporter && exporting">
        <ExportDialog
            :exporter="resource.table.exporter"
            :url="`${url ?? listUrl(panel.path, resource)}/exports`"
            :resource-url="base"
            :label="resource.pluralModelLabel"
            :action="exporting.action"
            :keys="exporting.keys"
            :except="exporting.except"
            :count="exporting.count"
            open
            @update:open="(open: boolean) => !open && emit('exported')"
        />
    </PartSuspense>
</template>
