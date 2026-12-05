/**
 * The library entry of `@halogenhq/react`, for host code that renders inside the panel: the persistent layout and the
 * contract of what a page passes it, the server-driven table, the form renderer with its store, the hooks, the
 * translator, the formatter of dates and numbers that the panel's columns and entries use, the schema types that
 * `halogen-schema` generates, and the panel's own UI primitives in the Precision tokens, which are stable API: a host
 * component composes them as the panel's pages do, and styles itself with utilities that its theme compiles with the
 * panel's own stylesheet (`@halogenhq/react/app.css`), against the same tokens.
 */

export { DataTable, type EmbeddedTable } from '@/components/data-table';
export { FormRenderer } from '@/components/form-renderer';
export { UnknownComponent } from '@/components/host-component';
export { Icon } from '@/components/icon';
export { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
export {
    AlertDialog,
    AlertDialogAction,
    AlertDialogCancel,
    AlertDialogContent,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
} from '@/components/ui/alert-dialog';
export { Avatar, AvatarFallback, AvatarImage } from '@/components/ui/avatar';
export { Badge } from '@/components/ui/badge';
export {
    Breadcrumb,
    BreadcrumbItem,
    BreadcrumbLink,
    BreadcrumbList,
    BreadcrumbPage,
    BreadcrumbSeparator,
} from '@/components/ui/breadcrumb';
export { Button } from '@/components/ui/button';
export { Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
export { Checkbox } from '@/components/ui/checkbox';
export { Collapsible, CollapsibleContent, CollapsibleTrigger } from '@/components/ui/collapsible';
export {
    Combobox,
    ComboboxChip,
    ComboboxChips,
    ComboboxChipsInput,
    ComboboxCollection,
    ComboboxContent,
    ComboboxEmpty,
    ComboboxGroup,
    ComboboxInput,
    ComboboxItem,
    ComboboxLabel,
    ComboboxList,
    ComboboxTrigger,
    ComboboxValue,
    useComboboxAnchor,
} from '@/components/ui/combobox';
export {
    Dialog,
    DialogContent,
    DialogDescription,
    DialogFooter,
    DialogHeader,
    DialogTitle,
} from '@/components/ui/dialog';
export {
    DropdownMenu,
    DropdownMenuCheckboxItem,
    DropdownMenuContent,
    DropdownMenuGroup,
    DropdownMenuItem,
    DropdownMenuLabel,
    DropdownMenuRadioGroup,
    DropdownMenuRadioItem,
    DropdownMenuSeparator,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
export {
    Field,
    FieldContent,
    FieldDescription,
    FieldError,
    FieldGroup,
    FieldLabel,
    FieldLegend,
    FieldSet,
    FieldTitle,
} from '@/components/ui/field';
export { Input } from '@/components/ui/input';
export {
    InputGroup,
    InputGroupAddon,
    InputGroupButton,
    InputGroupInput,
    InputGroupText,
} from '@/components/ui/input-group';
export { Label } from '@/components/ui/label';
export { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
export { RadioGroup, RadioGroupItem } from '@/components/ui/radio-group';
export {
    Select,
    SelectContent,
    SelectGroup,
    SelectItem,
    SelectLabel,
    SelectTrigger,
    SelectValue,
} from '@/components/ui/select';
export { Separator } from '@/components/ui/separator';
export {
    Sheet,
    SheetContent,
    SheetDescription,
    SheetFooter,
    SheetHeader,
    SheetTitle,
    SheetTrigger,
} from '@/components/ui/sheet';
export { Skeleton } from '@/components/ui/skeleton';
export { Switch } from '@/components/ui/switch';
export { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
export { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
export { Textarea } from '@/components/ui/textarea';
export { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
export { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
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
export { formatDate, formatNumber, useTimeZone, type DateOptions, type FormattedDate } from '@/lib/format';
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
