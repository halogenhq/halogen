// What a host's components compose inside the panel, as its own pages do: the patterns, the primitives, the form renderer
// with its store and the hooks. What the shell and the lists keep to themselves stays out, and what no renderer owns,
// such as the schema's types, the formatters and the registry, is `@halogenhq/core`'s.
// Halogen promises every name here.

export { default as FormRenderer } from '@/components/form/form-renderer.svelte';
export { default as UnknownComponent } from '@/components/unknown-component.svelte';
export { default as Icon } from '@/components/icon.svelte';
export { default as ActionButton, type ActionButtonProps } from '@/components/patterns/action-button.svelte';
export { default as Banner, type BannerTone } from '@/components/patterns/banner.svelte';
export { ComboboxEmpty } from '@/components/patterns/combobox-empty';
export { default as DescriptionList, type DescriptionItem } from '@/components/patterns/description-list.svelte';
export { default as DialogContent } from '@/components/patterns/dialog.svelte';
export { default as EmptyState } from '@/components/patterns/empty-state.svelte';
export { FilterButton, FilterChips, type FilterChip } from '@/components/patterns/filter-button';
export { PageHeader } from '@/components/patterns/page-header';
export { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
export { Section, type SectionProps, type SectionVariant } from '@/components/patterns/section';
export { default as SelectionBar } from '@/components/patterns/selection-bar.svelte';
export { default as SheetContent } from '@/components/patterns/sheet.svelte';
export { default as StatusBadge } from '@/components/patterns/status-badge.svelte';
export { default as StickyActionBar } from '@/components/patterns/sticky-action-bar.svelte';
export { Toolbar, type ToolbarItem } from '@/components/patterns/toolbar';
export { useIsBelow } from '@/lib/use-breakpoint.svelte';
export { Alert, AlertAction, AlertDescription, AlertTitle } from '@/components/ui/alert';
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
export {
    Card,
    CardAction,
    CardContent,
    CardDescription,
    CardFooter,
    CardHeader,
    CardTitle,
} from '@/components/ui/card';
export { Checkbox } from '@/components/ui/checkbox';
export { Collapsible, CollapsibleContent, CollapsibleTrigger } from '@/components/ui/collapsible';
export {
    Combobox,
    ComboboxChip,
    ComboboxChips,
    ComboboxChipsInput,
    ComboboxContent,
    ComboboxGroup,
    ComboboxInput,
    ComboboxItem,
    ComboboxLabel,
    ComboboxList,
    ComboboxTrigger,
    ComboboxValue,
    useComboboxAnchor,
} from '@/components/ui/combobox';
export { Dialog, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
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
export { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from '@/components/ui/empty';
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
export {
    Item,
    ItemActions,
    ItemContent,
    ItemDescription,
    ItemGroup,
    ItemMedia,
    ItemSeparator,
    ItemTitle,
} from '@/components/ui/item';
export { Label } from '@/components/ui/label';
export { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
export { Progress, ProgressLabel, ProgressValue } from '@/components/ui/progress';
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
export { Sheet, SheetDescription, SheetFooter, SheetHeader, SheetTitle, SheetTrigger } from '@/components/ui/sheet';
export { Skeleton } from '@/components/ui/skeleton';
export { Spinner } from '@/components/ui/spinner';
export { Switch } from '@/components/ui/switch';
export { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
export { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
export { Textarea } from '@/components/ui/textarea';
export { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
export { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
export { useFormContext } from '@/lib/use-form-context';
export { useFormSelector, useFormStore, type UseFormStoreOptions } from '@/lib/use-form-store.svelte';
export { useUnsavedChanges } from '@/lib/use-unsaved-changes.svelte';
export { default as AppLayout } from '@/layouts/app-layout.svelte';
export { useFormattingLocale, useTimeZone } from '@/lib/format';
export { useTranslator } from '@/lib/i18n';
export { useAuth, usePanel } from '@/lib/panel-context.svelte';
export { useIsWriting } from '@/lib/writes';
export type { CustomPage } from '@/lib/registry';
export { toast } from '@/lib/toast';
export type { LayoutProps } from '@/types';
