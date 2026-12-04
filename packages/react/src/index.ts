/**
 * The library entry of `@halogenhq/react`, for host code that renders inside the panel: the persistent layout and the
 * contract of what a page passes it, the server-driven table, the form renderer with its store, the hooks, the
 * translator, the formatter of dates and numbers that the panel's columns and entries use, and the schema types that
 * `halogen-schema` generates.
 */

export { DataTable, type EmbeddedTable } from '@/components/data-table';
export { FormRenderer } from '@/components/form-renderer';
export { UnknownComponent } from '@/components/host-component';
export { useAppearance, type Appearance } from '@/hooks/use-appearance';
export { useBulkSelection, type BulkSelection } from '@/hooks/use-bulk-selection';
export { useFilterLabels, type FilterLabels } from '@/hooks/use-filter-labels';
export { useFocusFirstError } from '@/hooks/use-focus-first-error';
export { useInitials } from '@/hooks/use-initials';
export { useIsMobile } from '@/hooks/use-mobile';
export { useQueryKey } from '@/hooks/use-query-key';
export { useRouteFocus } from '@/hooks/use-route-focus';
export { useUnsavedChanges } from '@/hooks/use-unsaved-changes';
export { default as AppLayout } from '@/layouts/app-layout';
export { useFormStore, type FormEndpoint, type FormStore, type FormStoreValues } from '@/lib/form-store';
export { formatDate, formatNumber, type FormattedDate } from '@/lib/format';
export { translator, useTranslator, type MessageKey, type Replacements, type Translator } from '@/lib/i18n';
export type {
    CustomColumnProps,
    CustomComponent,
    CustomEntryProps,
    CustomFieldProps,
    CustomPage,
    CustomPageProps,
    CustomWidgetProps,
    RenderHookProps,
} from '@/lib/registry';
export * from '@/types';
