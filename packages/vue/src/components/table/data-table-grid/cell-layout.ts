import type { ResourceRecord } from '@halogenhq/core';
import type { CellLayout as CoreCellLayout } from '@halogenhq/core/table';
import type { Column } from '@tanstack/vue-table';
import type { ListFeatures } from '@/lib/table-features';

export type CellLayout = CoreCellLayout<Column<ListFeatures, ResourceRecord, unknown>>;
